//! Advent of Code 2026 — Day 12: Unfathomable Workshop
//!
//! Rust port of the recursive room-compression solver (`solve.py`).
//!
//! The fully expanded workshop is 19^10 x 19^10 cells, so it can never be
//! materialized. Instead the geometry is compressed recursively:
//!
//! * **Depth 0** — each room deployed in mundane mode. Compute the 4x4
//!   matrix of shortest intra-room distances between its four wall doorways
//!   (portals).
//! * **Depth d (d >= 1)** — a room deployed as an H x H grid of depth d-1
//!   blocks (its recursive template). Build a graph whose nodes are
//!   `(sub-block, side)` pairs:
//!     - internal edges connect the four sides of a sub-block, weighted with
//!       the sub-block's depth d-1 distance matrix;
//!     - neighbouring sub-blocks are joined by a weight-1 edge when their
//!       facing doorways line up.
//!   A multi-source Dijkstra from each side of the whole block then yields
//!   the new 4x4 portal-distance matrix.
//! * A depth-`d` block is exactly *(d-1) recursive expansions + mundane
//!   deployment*, so **8 expansions => depth 9**. The answer is the
//!   left-to-right distance of room `T` at that depth.
//!
//! Differences from `solve.py` (both bugs there):
//!
//! 1. `solve.py` reads the depth-8 level for 8 expansions, which is off by
//!    one (depth 8 = 7 expansions). Verified against the puzzle example:
//!    depth 9 gives the stated 19,472,200, depth 8 gives 3,886,566.
//! 2. `solve.py` materializes doorway-position lists that grow as H^depth
//!    (~19^7 entries per side at the depth it needs — infeasible), and it
//!    hard-codes 19x19 diagrams so it cannot run the example at all. This
//!    port tracks positions only when actually needed: when every room has
//!    its doorways centred (true for both the example and the puzzle input),
//!    facing doorways align at *every* depth, so no position lists are
//!    required and the whole solve runs in milliseconds.
//!
//! Usage:
//!
//! ```text
//! day12 <puzzle.txt> [--expansions N] [--all-depths]
//! ```
//!
//! `--expansions` defaults to 8 (the puzzle's requirement); `--all-depths`
//! prints the left-to-right distance after every depth, which is handy for
//! validating against the example (depth 1 => 40, depth 9 => 19472200).

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::fs;
use std::process::exit;

/// "Infinity" for distance matrices; chosen so `saturating_add` stays well
/// below `u64::MAX` even for absurd depths.
const INF: u64 = u64::MAX / 4;

/// Side indices.
const L: usize = 0;
const R: usize = 1;
const T: usize = 2;
const B: usize = 3;

type Dist4 = [[u64; 4]; 4];

struct Puzzle {
    /// Side length of every room's diagrams.
    h: usize,
    /// Room names, in order of definition.
    names: Vec<char>,
    /// ASCII code -> room index.
    id_of: Vec<Option<usize>>,
    /// Recursive diagram per room: H*H room indices, row-major.
    rec: Vec<Vec<usize>>,
    /// Mundane diagram per room: H*H bools (`true` = open), row-major.
    mund: Vec<Vec<bool>>,
    /// The four doorway positions per room: `[left_row, right_row, top_col,
    /// bottom_col]` (exactly one opening per wall is guaranteed by the
    /// puzzle and validated while parsing).
    portals0: Vec<[usize; 4]>,
}

struct RoomData {
    /// `dist[s][t]`: fewest steps between a doorway on side `s` and one on
    /// side `t` within this block (minimum over all doorway pairs).
    dist: Dist4,
    /// Sorted, deduplicated doorway coordinates per side (row coordinate for
    /// L/R, column coordinate for T/B), relative to the block. Only needed
    /// when doorways do not line up uniformly; `None` otherwise.
    portals: Option<[Vec<u64>; 4]>,
}

struct Level {
    rooms: Vec<RoomData>,
    /// True when every room has identical doorway positions *and* facing
    /// walls match (`left_row == right_row`, `top_col == bottom_col`). Then
    /// every doorway aligns at every depth and adjacency never needs a
    /// position check. Uniformity is preserved by the recursion.
    uniform: bool,
}

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        exit(1);
    }
}

fn run() -> Result<(), String> {
    let mut path: Option<String> = None;
    let mut expansions: Option<usize> = None;
    let mut all_depths = false;
    let mut debug = false;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--expansions" => {
                let v = args
                    .next()
                    .ok_or("--expansions requires a number")?;
                expansions = Some(
                    v.parse()
                        .map_err(|_| format!("--expansions: invalid number {v:?}"))?,
                );
            }
            "--all-depths" => all_depths = true,
            "--debug" => debug = true,
            "--help" | "-h" => {
                println!("usage: day12 <puzzle.txt> [--expansions N] [--all-depths] [--debug]");
                return Ok(());
            }
            other if other.starts_with('-') => {
                return Err(format!("unknown option {other:?}"));
            }
            other => {
                if path.is_some() {
                    return Err("more than one puzzle file given".into());
                }
                path = Some(other.to_string());
            }
        }
    }
    let path = path.ok_or(
        "usage: day12 <puzzle.txt> [--expansions N] [--all-depths] [--debug]",
    )?;
    let expansions = expansions.unwrap_or(8);

    let puzzle = parse_puzzle(&path)?;
    let t_idx = puzzle
        .id_of
        .get(b'T' as usize)
        .copied()
        .flatten()
        .ok_or("puzzle has no room \"T\"")?;

    // Depth 0: each room on its own, mundane mode.
    let mut level = compute_depth0(&puzzle);
    if !level.uniform {
        eprintln!(
            "warning: doorways are not uniformly aligned; the compressed model \
             is exact at depth 1 but can underestimate at depth >= 2"
        );
    }
    if debug {
        for (rid, name) in puzzle.names.iter().enumerate() {
            print!("room {name}: ");
            for row in level.rooms[rid].dist {
                print!(" [");
                for (t, &d) in row.iter().enumerate() {
                    if t > 0 {
                        print!(",");
                    }
                    print!("{}", if d >= INF { "I".to_string() } else { d.to_string() });
                }
                print!("]");
            }
            println!();
        }
    }
    if all_depths {
        println!(
            "depth 0 (single mundane room {}): L->R = {}",
            puzzle.names[t_idx], level.rooms[t_idx].dist[L][R]
        );
    }

    // A depth-d block = (d-1) recursive expansions + mundane deployment, so
    // `expansions` recursive expansions end at depth `expansions + 1`.
    for d in 1..=expansions + 1 {
        level = compute_depth(d, &puzzle, &level)?;
        if debug {
            print!("depth {d} room T: ");
            for row in level.rooms[t_idx].dist {
                print!(" [");
                for (t, &val) in row.iter().enumerate() {
                    if t > 0 {
                        print!(",");
                    }
                    print!("{}", if val >= INF { "I".to_string() } else { val.to_string() });
                }
                print!("]");
            }
            println!();
        }
        if all_depths {
            println!(
                "depth {} ({} recursive expansions): L->R = {}",
                d,
                d - 1,
                level.rooms[t_idx].dist[L][R]
            );
        }
    }

    let answer = level.rooms[t_idx].dist[L][R];
    if answer >= INF {
        return Err("no path from the leftmost to the rightmost column".into());
    }
    println!("{answer}");
    Ok(())
}

// ---------------------------------------------------------------- parsing

fn parse_puzzle(path: &str) -> Result<Puzzle, String> {
    let text =
        fs::read_to_string(path).map_err(|e| format!("cannot read {path}: {e}"))?;
    let lines: Vec<&str> = text.lines().collect();

    let mut names: Vec<char> = Vec::new();
    let mut id_of: Vec<Option<usize>> = (0..128).map(|_| None).collect();
    let mut rec_lines: Vec<Vec<String>> = Vec::new();
    let mut mund_lines: Vec<Vec<String>> = Vec::new();
    let mut h: Option<usize> = None;

    let mut i = 0usize;
    while i < lines.len() {
        let Some(rest) = lines[i].strip_prefix("Room \"") else {
            i += 1;
            continue;
        };
        let mut chars = rest.chars();
        let name = chars
            .next()
            .ok_or_else(|| format!("malformed room header: {:?}", lines[i]))?;
        if chars.next() != Some('"') {
            return Err(format!("malformed room header: {:?}", lines[i]));
        }
        if (name as usize) >= id_of.len() {
            return Err(format!("room name {name:?} is not an ASCII character"));
        }
        i += 1;
        skip_blanks(&lines, &mut i);
        let rec = read_block(&lines, &mut i)?;
        skip_blanks(&lines, &mut i);
        let mund = read_block(&lines, &mut i)?;

        // Validate diagrams: square, consistent side length.
        if rec.len() != mund.len() || rec.is_empty() {
            return Err(format!("room {name}: diagram line count mismatch"));
        }
        let rh = rec.len();
        for (label, block) in [("recursive", &rec), ("mundane", &mund)] {
            if block.len() != rh || block.iter().any(|l| l.chars().count() != rh) {
                return Err(format!("room {name}: {label} diagram is not {rh}x{rh}"));
            }
        }
        match h {
            None => h = Some(rh),
            Some(hh) if hh != rh => {
                return Err(format!("room {name}: side length {rh} != {hh}"))
            }
            _ => {}
        }

        if let Some(old) = id_of.get(name as usize).copied().flatten() {
            return Err(format!(
                "duplicate room {} (first defined at index {old})",
                name
            ));
        }
        id_of[name as usize] = Some(names.len());
        names.push(name);
        rec_lines.push(rec);
        mund_lines.push(mund);
    }

    let h = h.ok_or("no rooms found in puzzle file")?;
    let n = names.len();

    // Resolve recursive-diagram characters to room indices.
    let mut rec: Vec<Vec<usize>> = Vec::with_capacity(n);
    for (rid, block) in rec_lines.iter().enumerate() {
        let mut row = Vec::with_capacity(h * h);
        for line in block {
            for ch in line.chars() {
                let id = id_of
                    .get(ch as usize)
                    .copied()
                    .flatten()
                    .ok_or_else(|| {
                        format!("room {} references unknown room {ch:?}", names[rid])
                    })?;
                row.push(id);
            }
        }
        rec.push(row);
    }

    // Mundane diagrams + doorway validation (exactly one opening per wall).
    let mut mund: Vec<Vec<bool>> = Vec::with_capacity(n);
    let mut portals0: Vec<[usize; 4]> = Vec::with_capacity(n);
    for (rid, block) in mund_lines.iter().enumerate() {
        let mut cells = vec![false; h * h];
        for (r, line) in block.iter().enumerate() {
            for (c, ch) in line.chars().enumerate() {
                match ch {
                    '.' => cells[r * h + c] = true,
                    '#' => cells[r * h + c] = false,
                    other => {
                        return Err(format!(
                            "room {}: unexpected character {other:?} in mundane diagram",
                            names[rid]
                        ))
                    }
                }
            }
        }
        let wall = |side: usize| -> Vec<usize> {
            match side {
                L => (0..h).filter(|&r| cells[r * h]).collect(),
                R => (0..h).filter(|&r| cells[r * h + h - 1]).collect(),
                T => (0..h).filter(|&c| cells[c]).collect(),
                _ => (0..h).filter(|&c| cells[(h - 1) * h + c]).collect(),
            }
        };
        let doors: Vec<Vec<usize>> = (0..4).map(wall).collect();
        for (side, d) in doors.iter().enumerate() {
            if d.len() != 1 {
                return Err(format!(
                    "room {}: side {side} has {} openings (expected exactly 1)",
                    names[rid],
                    d.len()
                ));
            }
        }
        portals0.push([doors[0][0], doors[1][0], doors[2][0], doors[3][0]]);
        mund.push(cells);
    }

    Ok(Puzzle {
        h,
        names,
        id_of,
        rec,
        mund,
        portals0,
    })
}

fn skip_blanks(lines: &[&str], i: &mut usize) {
    while *i < lines.len() && lines[*i].trim().is_empty() {
        *i += 1;
    }
}

fn read_block(lines: &[&str], i: &mut usize) -> Result<Vec<String>, String> {
    let mut block = Vec::new();
    while *i < lines.len() && !lines[*i].trim().is_empty() {
        block.push(lines[*i].to_string());
        *i += 1;
    }
    if block.is_empty() {
        return Err("unexpected end of file inside a room diagram".into());
    }
    Ok(block)
}

// ---------------------------------------------------------------- depth 0

fn compute_depth0(puzzle: &Puzzle) -> Level {
    let h = puzzle.h;
    let uniform = is_uniform(puzzle);
    let mut rooms = Vec::with_capacity(puzzle.names.len());

    for rid in 0..puzzle.names.len() {
        let cells = &puzzle.mund[rid];
        // Doorway cell indices: L, R, T, B.
        let [lr, rr, tc, bc] = puzzle.portals0[rid];
        let portals = [lr * h, rr * h + h - 1, tc, (h - 1) * h + bc];

        let mut dist = [[INF; 4]; 4];
        for s in 0..4 {
            // Plain BFS inside the mundane room from doorway `s`.
            let mut d = vec![u32::MAX; h * h];
            d[portals[s]] = 0;
            let mut q = vec![portals[s]];
            let mut head = 0;
            while head < q.len() {
                let cur = q[head];
                head += 1;
                let (cr, cc) = ((cur / h) as isize, (cur % h) as isize);
                for (dr, dc) in [(0isize, 1), (0, -1), (1, 0), (-1, 0)] {
                    let (nr, nc) = (cr + dr, cc + dc);
                    if nr < 0 || nr >= h as isize || nc < 0 || nc >= h as isize {
                        continue;
                    }
                    let n = (nr * h as isize + nc) as usize;
                    if cells[n] && d[n] == u32::MAX {
                        d[n] = d[cur] + 1;
                        q.push(n);
                    }
                }
            }
            for t in 0..4 {
                dist[s][t] = if d[portals[t]] == u32::MAX {
                    INF
                } else {
                    d[portals[t]] as u64
                };
            }
        }
        // When doorways are not uniformly aligned, deeper levels need to
        // know where they are: keep the (single) coordinate per side.
        let portal_lists = if uniform {
            None
        } else {
            Some([
                vec![lr as u64],
                vec![rr as u64],
                vec![tc as u64],
                vec![bc as u64],
            ])
        };
        rooms.push(RoomData {
            dist,
            portals: portal_lists,
        });
    }

    Level { rooms, uniform }
}

/// Sufficient condition for "every doorway aligns at every depth": all rooms
/// share identical doorway positions, and facing walls carry them at the
/// same coordinate (`left_row == right_row`, `top_col == bottom_col`).
fn is_uniform(puzzle: &Puzzle) -> bool {
    let Some(first) = puzzle.portals0.first() else {
        return false;
    };
    if first[L] != first[R] || first[T] != first[B] {
        return false;
    }
    puzzle.portals0.iter().all(|p| *p == *first)
}

// ---------------------------------------------------------------- depth d

fn compute_depth(d: usize, puzzle: &Puzzle, prev: &Level) -> Result<Level, String> {
    let h = puzzle.h;
    // Side length of a depth d-1 block: h^d. (Depth-d blocks are h^(d+1).)
    let sub_size = h
        .checked_pow(d as u32)
        .ok_or("expansion depth too large (overflow)")? as u64;

    let num_nodes = h * h * 4;
    let mut rooms = Vec::with_capacity(puzzle.names.len());

    for rid in 0..puzzle.names.len() {
        let rec = &puzzle.rec[rid];

        // Graph nodes: (sub-block i*h+j, side) => node id (i*h+j)*4 + side.
        let mut adj: Vec<Vec<(usize, u64)>> = vec![Vec::new(); num_nodes];

        // Internal edges: the four sides of each sub-block, weighted with the
        // sub-block's distance matrix.
        for (idx, &sub) in rec.iter().enumerate() {
            let pd = &prev.rooms[sub];
            let base = idx * 4;
            for s in 0..4 {
                for t in 0..4 {
                    if s != t && pd.dist[s][t] < INF {
                        adj[base + s].push((base + t, pd.dist[s][t]));
                    }
                }
            }
        }

        // Edges between neighbouring sub-blocks (weight 1 per doorway step).
        if prev.uniform {
            // All doorways line up: connect everything.
            for i in 0..h {
                for j in 0..h - 1 {
                    let a = (i * h + j) * 4 + R;
                    let b = (i * h + j + 1) * 4 + L;
                    adj[a].push((b, 1));
                    adj[b].push((a, 1));
                }
            }
            for i in 0..h - 1 {
                for j in 0..h {
                    let a = (i * h + j) * 4 + B;
                    let b = ((i + 1) * h + j) * 4 + T;
                    adj[a].push((b, 1));
                    adj[b].push((a, 1));
                }
            }
        } else {
            // Faithful to solve.py: doorways connect only when their
            // positions line up. Both lists are sorted, so intersection is
            // a linear two-pointer scan.
            let portals = prev
                .rooms
                .iter()
                .map(|r| r.portals.as_ref())
                .collect::<Option<Vec<_>>>()
                .ok_or("internal error: portal lists missing")?;
            for i in 0..h {
                for j in 0..h - 1 {
                    let a = rec[i * h + j];
                    let b = rec[i * h + j + 1];
                    if intersects(&portals[a][R], &portals[b][L]) {
                        let na = (i * h + j) * 4 + R;
                        let nb = (i * h + j + 1) * 4 + L;
                        adj[na].push((nb, 1));
                        adj[nb].push((na, 1));
                    }
                }
            }
            for i in 0..h - 1 {
                for j in 0..h {
                    let a = rec[i * h + j];
                    let b = rec[(i + 1) * h + j];
                    if intersects(&portals[a][B], &portals[b][T]) {
                        let na = (i * h + j) * 4 + B;
                        let nb = ((i + 1) * h + j) * 4 + T;
                        adj[na].push((nb, 1));
                        adj[nb].push((na, 1));
                    }
                }
            }
        }

        // Doorway node sets on each side of the whole block: one node per
        // boundary sub-block (h nodes per side).
        let sides: Vec<Vec<usize>> = vec![
            (0..h).map(|i| (i * h) * 4 + L).collect(),
            (0..h).map(|i| (i * h + h - 1) * 4 + R).collect(),
            (0..h).map(|j| j * 4 + T).collect(),
            (0..h).map(|j| ((h - 1) * h + j) * 4 + B).collect(),
        ];

        // Multi-source Dijkstra from each side; the new distance matrix is
        // the cheapest arrival at every node of the opposite side's set.
        let mut dist = [[INF; 4]; 4];
        for src in 0..4 {
            let dv = dijkstra(num_nodes, &adj, &sides[src]);
            for dst in 0..4 {
                dist[src][dst] = sides[dst].iter().map(|&n| dv[n]).min().unwrap_or(INF);
            }
        }

        // Doorway position lists for the next level (only needed when the
        // doorways are not uniformly aligned).
        let portals = if prev.uniform {
            None
        } else {
            Some(build_portals(rec, prev, h, sub_size)?)
        };

        rooms.push(RoomData { dist, portals });
    }

    Ok(Level {
        rooms,
        uniform: prev.uniform,
    })
}

/// Sorted two-pointer intersection test.
fn intersects(a: &[u64], b: &[u64]) -> bool {
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        if a[i] == b[j] {
            return true;
        }
        if a[i] < b[j] {
            i += 1;
        } else {
            j += 1;
        }
    }
    false
}

/// Doorway coordinates on each side of the depth-d block: the boundary
/// sub-blocks' doorways, shifted into the block's coordinate frame.
fn build_portals(
    rec: &[usize],
    prev: &Level,
    h: usize,
    sub_size: u64,
) -> Result<[Vec<u64>; 4], String> {
    let mut out: [Vec<u64>; 4] = [Vec::new(), Vec::new(), Vec::new(), Vec::new()];
    let mut push = |side: usize, coords: &[u64], offset: u64| {
        out[side].extend(coords.iter().map(|&c| c + offset));
    };
    let list = |rid: usize, side: usize| -> Result<&[u64], String> {
        prev.rooms[rid]
            .portals
            .as_ref()
            .map(|p| p[side].as_slice())
            .ok_or_else(|| "internal error: portal list missing".to_string())
    };
    for i in 0..h {
        push(L, list(rec[i * h], L)?, i as u64 * sub_size);
        push(R, list(rec[i * h + h - 1], R)?, i as u64 * sub_size);
    }
    for j in 0..h {
        push(T, list(rec[j], T)?, j as u64 * sub_size);
        push(B, list(rec[(h - 1) * h + j], B)?, j as u64 * sub_size);
    }
    for v in out.iter_mut() {
        v.sort_unstable();
        v.dedup();
    }
    Ok(out)
}

fn dijkstra(num_nodes: usize, adj: &[Vec<(usize, u64)>], sources: &[usize]) -> Vec<u64> {
    let mut dist = vec![INF; num_nodes];
    let mut heap: BinaryHeap<Reverse<(u64, usize)>> = BinaryHeap::new();
    for &s in sources {
        dist[s] = 0;
        heap.push(Reverse((0, s)));
    }
    while let Some(Reverse((d, u))) = heap.pop() {
        if d > dist[u] {
            continue;
        }
        for &(v, w) in &adj[u] {
            let nd = d.saturating_add(w);
            if nd < dist[v] {
                dist[v] = nd;
                heap.push(Reverse((nd, v)));
            }
        }
    }
    dist
}
