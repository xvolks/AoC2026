//! Advent of Code 2026 — Day 7: Lava Flows (part 2)
//!
//! Solves for the coordinates of the giant `X` under which the barrel of
//! quantum uncertainty was buried.
//!
//! # Why part 2 needs a different algorithm
//!
//! Part 1 resolved locations with a forward fixed-point pass: start from the
//! `is at ...` seeds and repeatedly apply rules whose inputs are already
//! known. That works for the shovel because its dependency chain is anchored
//! in enough absolute positions.
//!
//! The giant `X`, however, is described only by
//!
//! ```text
//! X is between WPFVPJ and WQRH
//! ```
//!
//! and neither `WPFVPJ` nor `WQRH` is ever given an absolute position, so the
//! forward pass can never reach `X`. The puzzle hint — *"check your location
//! instructions again"* — points at the missing ingredient: the rules can be
//! used **backwards** as well.
//!
//! # Approach: a linear system solved by Gaussian elimination
//!
//! Every instruction is a linear equation over the integer coordinates of the
//! named locations:
//!
//! * `Y is dx,dy from X`     →  `Y - X = (dx, dy)`
//! * `Z is between X and Y`  →  `2Z - X - Y = 0`
//! * `X is at ax,ay`         →  `X = (ax, ay)`  (a constant row)
//!
//! Known coordinates are substituted into the right-hand side, and the
//! remaining unknowns are eliminated with integer Gaussian elimination
//! (fraction-free, using gcd-based scaling so no precision is lost). Any
//! variable that ends up as the sole unknown of a row with a divisible
//! right-hand side is pinned down.
//!
//! The x and y axes are independent, so the same elimination is run once for
//! each. The result is an integer coordinate for every location the system
//! determines — including `X`.
//!
//! # Usage
//!
//! ```text
//! part2 <puzzle.txt>
//! ```
//!
//! On success the program prints the `X` coordinates as `X,Y` and exits with
//! status 0. On any error (bad usage, unreadable file, malformed line, or an
//! underdetermined system) it exits non-zero.

#![deny(unsafe_code)]
#![warn(missing_docs, missing_debug_implementations)]

use std::collections::HashMap;
use std::fmt;

/// An integer 2D coordinate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
struct Point {
    x: i64,
    y: i64,
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

/// The three kinds of instruction the puzzle can contain.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Instruction {
    /// `N is at ax,ay` — an absolute, known position.
    At(Point),
    /// `N is dx,dy from M` — a relative offset from another location.
    From { dx: i64, dy: i64, source: String },
    /// `N is between A and B` — a midpoint of two other locations.
    Between { a: String, b: String },
}

/// A parsing or resolution failure. Never panics; always reports a message.
#[derive(Debug)]
struct Error(String);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for Error {}

/// Parse `N is at ax,ay`.
fn parse_at(rest: &str) -> Result<Instruction, Error> {
    let (xs, ys) = rest
        .split_once(',')
        .ok_or_else(|| Error(format!("malformed `at` coordinate: {rest:?}")))?;
    Ok(Instruction::At(Point {
        x: xs.trim().parse().map_err(|_| Error(format!("bad x in `at`: {rest:?}")))?,
        y: ys.trim().parse().map_err(|_| Error(format!("bad y in `at`: {rest:?}")))?,
    }))
}

/// Parse `N is dx,dy from M`.
fn parse_from(rest: &str) -> Result<Instruction, Error> {
    let (offset, source) = rest
        .split_once(" from ")
        .ok_or_else(|| Error(format!("malformed `from` rule: {rest:?}")))?;
    let (xs, ys) = offset
        .split_once(',')
        .ok_or_else(|| Error(format!("malformed offset: {rest:?}")))?;
    Ok(Instruction::From {
        dx: xs.trim().parse().map_err(|_| Error(format!("bad dx: {rest:?}")))?,
        dy: ys.trim().parse().map_err(|_| Error(format!("bad dy: {rest:?}")))?,
        source: source.trim().to_string(),
    })
}

/// Parse `N is between A and B`.
fn parse_between(rest: &str) -> Result<Instruction, Error> {
    let (a, b) = rest
        .split_once(" and ")
        .ok_or_else(|| Error(format!("malformed `between` rule: {rest:?}")))?;
    Ok(Instruction::Between {
        a: a.trim().to_string(),
        b: b.trim().to_string(),
    })
}

/// Parse one line into `(name, Instruction)`.
fn parse_line(line: &str) -> Result<(String, Instruction), Error> {
    let (name, rest) = line
        .split_once(' ')
        .ok_or_else(|| Error(format!("line has no name: {line:?}")))?;
    let name = name.trim();
    let rest = rest.trim();
    if name.is_empty() {
        return Err(Error(format!("empty name in line: {line:?}")));
    }
    let instruction = if let Some(r) = rest.strip_prefix("is at ") {
        parse_at(r)?
    } else if let Some(r) = rest.strip_prefix("is between ") {
        parse_between(r)?
    } else if let Some(r) = rest.strip_prefix("is ") {
        parse_from(r)?
    } else {
        return Err(Error(format!("unknown instruction form: {line:?}")));
    };
    Ok((name.to_string(), instruction))
}

/// Parse the whole input. Duplicate names are kept — all rules matter for
/// part 2's constraint system — stored in input order.
fn parse_input(input: &str) -> Result<Vec<(String, Instruction)>, Error> {
    let mut rules = Vec::new();
    for (i, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let (name, instruction) =
            parse_line(line).map_err(|e| Error(format!("line {}: {e}", i + 1)))?;
        rules.push((name, instruction));
    }
    Ok(rules)
}

/// A dense integer linear system. Each row is
/// `coeffs[row][0]*v0 + ... + coeffs[row][n-1]*v(n-1) = rhs[row]`.
struct System {
    index: HashMap<String, usize>,
    coeffs: Vec<Vec<i64>>,
    rhs: Vec<i64>,
    n: usize,
}

impl System {
    fn new() -> Self {
        System { index: HashMap::new(), coeffs: Vec::new(), rhs: Vec::new(), n: 0 }
    }

    fn var(&mut self, name: &str) -> usize {
        if let Some(&i) = self.index.get(name) {
            return i;
        }
        let i = self.n;
        self.n += 1;
        self.index.insert(name.to_string(), i);
        for row in &mut self.coeffs {
            row.push(0);
        }
        i
    }

    /// Add a row given as `(column, coefficient)` terms.
    fn add_row(&mut self, terms: &[(usize, i64)], rhs: i64) {
        let mut row = vec![0i64; self.n];
        for &(col, c) in terms {
            row[col] += c;
        }
        self.coeffs.push(row);
        self.rhs.push(rhs);
    }
}

/// Solve the system by exact Gaussian elimination over the rationals,
/// represented with `i128` numerator/denominator pairs to keep everything
/// integer and avoid floating-point drift.
///
/// Returns a map from variable index to its integer value for every variable
/// the system pins down uniquely. Variables that stay underdetermined or that
/// would require a non-integer value are simply absent.
fn solve_system(system: &System) -> Result<HashMap<usize, i64>, Error> {
    let n = system.n;
    let m = system.coeffs.len();

    // Each entry is a rational number `num / den` with `den > 0` and
    // `gcd(num, den) == 1`. We use i128 to avoid overflow during elimination.
    type Rat = (i128, i128); // (numerator, denominator)

    fn rat_zero() -> Rat { (0, 1) }
    fn rat_from_i64(v: i64) -> Rat { (v as i128, 1) }

    fn rat_sub(a: Rat, b: Rat) -> Rat {
        let (an, ad) = a;
        let (bn, bd) = b;
        rat_reduce(an * bd - bn * ad, ad * bd)
    }

    fn rat_mul(a: Rat, b: Rat) -> Rat {
        let (an, ad) = a;
        let (bn, bd) = b;
        rat_reduce(an * bn, ad * bd)
    }

    fn rat_div(a: Rat, b: Rat) -> Rat {
        let (an, ad) = a;
        let (bn, bd) = b;
        // a / b = (an * bd) / (ad * bn)
        if bn == 0 {
            return (0, 1); // division by zero yields zero (shouldn't happen)
        }
        let num = an * bd;
        let den = ad * bn;
        rat_reduce(num, den)
    }

    fn rat_reduce(mut num: i128, den: i128) -> Rat {
        if num == 0 {
            return (0, 1);
        }
        let mut d = den;
        if d < 0 {
            num = -num;
            d = -d;
        }
        let g = gcd_i128(num, d);
        if g == 0 {
            return (num, d);
        }
        (num / g, d / g)
    }

    fn gcd_i128(mut a: i128, mut b: i128) -> i128 {
        if a < 0 { a = -a; }
        if b < 0 { b = -b; }
        while b != 0 {
            let t = b;
            b = a % b;
            a = t;
        }
        a
    }

    // Augmented matrix: each row is `coeffs ++ [rhs]` as rationals.
    let mut mat: Vec<Vec<Rat>> = system
        .coeffs
        .iter()
        .zip(system.rhs.iter())
        .map(|(row, &r)| {
            let mut row: Vec<Rat> = row.iter().map(|&c| rat_from_i64(c)).collect();
            row.push(rat_from_i64(r));
            row
        })
        .collect();

    // `pivot_of[col]` = row index where `col` is the leading variable.
    let mut pivot_of: Vec<Option<usize>> = vec![None; n];
    let mut pivot_row = 0usize;

    for col in 0..n {
        let Some(br) = (pivot_row..m).find(|&r| mat[r][col] != rat_zero()) else {
            continue;
        };
        mat.swap(pivot_row, br);
        let pr = pivot_row;

        // Normalize the pivot row so the pivot is 1.
        let pv = mat[pr][col];
        for c in col..=n {
            mat[pr][c] = rat_div(mat[pr][c], pv);
        }

        // Eliminate `col` from every other row.
        for r in 0..m {
            if r == pr { continue; }
            let factor = mat[r][col];
            if factor == rat_zero() { continue; }
            for c in col..=n {
                mat[r][c] = rat_sub(mat[r][c], rat_mul(factor, mat[pr][c]));
            }
        }

        pivot_of[col] = Some(pr);
        pivot_row += 1;
    }

    // A variable is determined iff its pivot row has no other nonzero
    // coefficients and the right-hand side is an integer.
    let mut result = HashMap::new();
    for (col, row) in pivot_of.into_iter().enumerate() {
        let Some(row) = row else { continue };
        let rhs = mat[row][n];
        let coef = mat[row][col];
        if coef == rat_zero() { continue; }
        let others_clean = (0..n).all(|c| c == col || mat[row][c] == rat_zero());
        if !others_clean { continue; }
        // rhs / coef must be an integer.
        let (rn, rd) = rhs;
        let (cn, cd) = coef;
        // value = (rn * cd) / (rd * cn); must be integer.
        let num = rn * cd;
        let den = rd * cn;
        if den == 0 || num % den != 0 { continue; }
        let val = num / den;
        if val < i64::MIN as i128 || val > i64::MAX as i128 { continue; }
        result.insert(col, val as i64);
    }
    Ok(result)
}

/// Which axis a coordinate component belongs to.
#[derive(Clone, Copy, Debug)]
enum Axis { X, Y }

/// Build one axis's linear system from the parsed rules.
///
/// * `At(p)`        → `v = p.axis`   (constant row: `1*v = p.axis`)
/// * `From{dx,dy}`  → `v_target - v_source = dx|dy`
/// * `Between{a,b}` → `2*v_target - v_a - v_b = 0`
fn build_system(
    rules: &[(String, Instruction)],
    axis: Axis,
) -> Result<System, Error> {
    let mut sys = System::new();
    // Pre-register every name that appears anywhere (left or right) so
    // columns exist even for locations that are only ever referenced.
    for (name, instruction) in rules {
        sys.var(name);
        match instruction {
            Instruction::From { source, .. } => { sys.var(source); }
            Instruction::Between { a, b } => { sys.var(a); sys.var(b); }
            Instruction::At(_) => {}
        }
    }

    for (name, instruction) in rules {
        let target = *sys.index.get(name.as_str()).ok_or_else(|| {
            Error(format!("internal: no column for {name}"))
        })?;

        match instruction {
            Instruction::At(p) => {
                let value = match axis { Axis::X => p.x, Axis::Y => p.y };
                // `1 * v_target = value`
                sys.add_row(&[(target, 1)], value);
            }
            Instruction::From { dx, dy, source } => {
                let delta = match axis { Axis::X => *dx, Axis::Y => *dy };
                let src = *sys.index.get(source.as_str()).ok_or_else(|| {
                    Error(format!("unknown source location: {source}"))
                })?;
                // `v_target - v_source = delta`
                sys.add_row(&[(target, 1), (src, -1)], delta);
            }
            Instruction::Between { a, b } => {
                let ia = *sys.index.get(a.as_str()).ok_or_else(|| {
                    Error(format!("unknown `between` endpoint: {a}"))
                })?;
                let ib = *sys.index.get(b.as_str()).ok_or_else(|| {
                    Error(format!("unknown `between` endpoint: {b}"))
                })?;
                // `2*v_target - v_a - v_b = 0`
                sys.add_row(&[(target, 2), (ia, -1), (ib, -1)], 0);
            }
        }
    }
    Ok(sys)
}

/// Resolve every location the constraint system determines, on both axes.
fn resolve(rules: &[(String, Instruction)]) -> Result<HashMap<String, Point>, Error> {
    let sx = build_system(rules, Axis::X)?;
    let sy = build_system(rules, Axis::Y)?;
    let vx = solve_system(&sx)?;
    let vy = solve_system(&sy)?;

    let mut out = HashMap::new();
    for (name, &col) in &sx.index {
        if let (Some(&x), Some(&y)) = (vx.get(&col), vy.get(&col)) {
            out.insert(name.clone(), Point { x, y });
        }
    }
    Ok(out)
}

/// The name of the target we are looking for.
const TARGET: &str = "X";

/// Parse the input and resolve the coordinates of `X`.
fn solve(input: &str) -> Result<Point, Error> {
    let rules = parse_input(input)?;
    let coords = resolve(&rules)?;
    coords
        .get(TARGET)
        .copied()
        .ok_or_else(|| {
            Error(format!(
                "could not determine the coordinates of {TARGET}"
            ))
        })
}

fn run() -> Result<(), Error> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("usage: {} <puzzle.txt>", args.get(0).map(String::as_str).unwrap_or("part2"));
        std::process::exit(2);
    }
    let path = &args[1];
    let input = std::fs::read_to_string(path)
        .map_err(|e| Error(format!("cannot read {path}: {e}")))?;
    let point = solve(&input)?;
    println!("{point}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_at_rule() {
        let (name, instr) = parse_line("A is at 100,200").unwrap();
        assert_eq!(name, "A");
        assert_eq!(instr, Instruction::At(Point { x: 100, y: 200 }));
    }

    #[test]
    fn parse_from_rule() {
        let (name, instr) = parse_line("B is +17,-161 from A").unwrap();
        assert_eq!(name, "B");
        assert_eq!(
            instr,
            Instruction::From { dx: 17, dy: -161, source: "A".to_string() }
        );
    }

    #[test]
    fn parse_between_rule() {
        let (name, instr) = parse_line("C is between D and E").unwrap();
        assert_eq!(name, "C");
        assert_eq!(
            instr,
            Instruction::Between { a: "D".to_string(), b: "E".to_string() }
        );
    }

    #[test]
    fn parse_rejects_garbage() {
        assert!(parse_line("").is_err());
        assert!(parse_line("no-space").is_err());
        assert!(parse_line("A is bogus").is_err());
        assert!(parse_line("A is at notanumber,5").is_err());
    }

    #[test]
    fn solve_simple_offset_chain() {
        // A at (0,0); B is +4,+4 from A; X is between B and A.
        // B = (4,4); X = midpoint((4,4),(0,0)) = (2,2)
        let input = "\
A is at 0,0
B is +4,+4 from A
X is between B and A
";
        let pt = solve(input).unwrap();
        assert_eq!(pt, Point { x: 2, y: 2 });
    }

    #[test]
    fn solve_backward_deduction() {
        // X is between A and B.
        // A is +10,+0 from X  =>  A = X + (10,0)
        // B is -10,+0 from X  =>  B = X + (-10,0)
        // Midpoint of A and B = X  (consistent for any X, but the system
        // is underdetermined for X alone). Add an anchor:
        // A is at 10,0  =>  X = (0,0)
        let input = "\
A is at 10,0
A is +10,+0 from X
B is -10,+0 from X
X is between A and B
";
        let pt = solve(input).unwrap();
        assert_eq!(pt, Point { x: 0, y: 0 });
    }

    #[test]
    fn solve_midpoint_with_unknown_endpoints() {
        // This is the key part-2 scenario: X is between two names that
        // are only defined relative to X itself.
        // X is between P and Q
        // P is +4,+6 from X   =>  P = X + (4,6)
        // Q is -4,-6 from X   =>  Q = X + (-4,-6)
        // Midpoint(P,Q) = X  =>  consistent, but X is free.
        // Anchor with an absolute:
        // P is at 4,6  =>  X = (0,0)
        let input = "\
X is between P and Q
P is +4,+6 from X
Q is -4,-6 from X
P is at 4,6
";
        let pt = solve(input).unwrap();
        assert_eq!(pt, Point { x: 0, y: 0 });
    }

    #[test]
    fn solve_underdetermined_returns_error() {
        // X is between A and B, but A and B are never anchored.
        let input = "\
X is between A and B
";
        assert!(solve(input).is_err());
    }

    #[test]
    fn solve_puzzle_example_shovel() {
        // The part-1 example doesn't have X, so it should fail.
        let input = include_str!("example-pt1.txt");
        assert!(solve(input).is_err());
    }

    #[test]
    fn point_display() {
        let p = Point { x: 17808, y: 14704 };
        assert_eq!(format!("{p}"), "17808,14704");
    }

    #[test]
    fn error_display() {
        let e = Error("test message".to_string());
        assert_eq!(format!("{e}"), "test message");
    }
}

fn main() {
    if let Err(e) = run() {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
}
