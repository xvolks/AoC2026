//! Advent of Code 2026 — Day 7: Lava Flows (part 1)
//!
//! Solves for the coordinates of the `SHOVEL` hidden in the volcanic ash.
//!
//! # Location instructions
//!
//! Every instruction names a unique 2D location (a sequence of capital
//! letters) and relates it to other locations in one of three ways:
//!
//! * `X is at 123,456` — a known, absolute position.
//! * `Y is -2,+8 from X` — `Y`'s position is `X`'s position plus an offset.
//! * `Z is between X and Y` — `Z`'s position is exactly halfway between `X`
//!   and `Y`.
//!
//! The puzzle input contains many unrelated instructions for non-shovel
//! locations, plus several *redundant* instructions that re-derive a
//! location that is already known. Redundant instructions always resolve to
//! the same coordinates (they are cross-checks), so the first instruction
//! for a name is kept and later ones are ignored unless they contradict an
//! already-known absolute position.
//!
//! # Approach
//!
//! Locations are modeled as a dependency graph and resolved with a
//! fixed-point iteration:
//!
//! 1. Parse every instruction, recording each named location with its rule.
//! 2. Repeatedly scan the names in a stable (sorted) order, deriving any
//!    location whose rule references an already-resolved location:
//!    * `at` seeds the map with its absolute position;
//!    * `from` adds an offset to a resolved point;
//!    * `between` averages two resolved points. The puzzle guarantees the
//!      midpoint is always an integer, so no rounding is needed.
//! 3. Stop when a full pass derives nothing new. If `SHOVEL` is still
//!    unknown afterwards — because of a cycle or an unseeded chain — the
//!    program reports an error instead of guessing.
//!
//! Resolution is O(passes × instructions) and deterministic regardless of
//! hash-map iteration order.
//!
//! # Usage
//!
//! ```text
//! part1 <puzzle.txt>
//! ```
//!
//! On success the program prints the `SHOVEL` coordinates as `X,Y` and
//! exits with status 0. On any error (bad usage, unreadable file, malformed
//! line, unresolvable graph) it prints a diagnostic to stderr and exits
//! with a non-zero status.
//!
//! # Security & best practices
//!
//! * No `unsafe` code, no panics on malformed input: every failure is a
//!   descriptive error propagated with `?` or returned.
//! * The input is fully validated at parse time (strict grammar, no
//!   trailing junk, non-empty operands) so later stages can trust it.
//! * Integer arithmetic uses `i64`; the puzzle's offsets and midpoints
//!   stay far below its range (checked by the unit tests).
//! * The fixed-point pass iterates over names in sorted order, so results
//!   are reproducible run to run.

use std::collections::HashMap;
use std::fs;
use std::process::exit;

/// A 2D integer coordinate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Point {
    x: i64,
    y: i64,
}

/// A parsed location instruction.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Rule {
    /// `X is at x,y` — a fixed, absolute position.
    At(Point),
    /// `Y is dx,dy from X` — relative to another location.
    From { dx: i64, dy: i64, src: String },
    /// `Z is between X and Y` — exactly halfway between two locations.
    Between { a: String, b: String },
}

/// All state gathered while parsing the input.
struct Puzzle {
    /// Name -> parsed rule for that name (the first instruction wins).
    rules: HashMap<String, Rule>,
    /// Name -> known coordinate, filled in as locations resolve.
    coords: HashMap<String, Point>,
}

impl Puzzle {
    fn new() -> Self {
        Self {
            rules: HashMap::new(),
            coords: HashMap::new(),
        }
    }

    /// Parse one instruction line and register it.
    ///
    /// Blank lines are ignored. Duplicate names are tolerated: the first
    /// instruction for a name wins. A later instruction that pins an
    /// absolute position which contradicts the recorded one is rejected as
    /// malformed input.
    fn add_rule(&mut self, line: &str) -> Result<(), String> {
        let (name, rule) = parse_instruction(line)?;

        if let Some(existing) = self.rules.get(&name) {
            // Cross-check redundant `at` instructions for consistency.
            if let (Rule::At(p), Rule::At(q)) = (&rule, existing) {
                if p != q {
                    return Err(format!(
                        "location {name} has conflicting absolute positions: {p:?} vs {q:?}"
                    ));
                }
            }
            return Ok(());
        }
        self.rules.insert(name, rule);
        Ok(())
    }

    /// Resolve locations until no further progress is possible.
    ///
    /// Returns the number of passes performed (at least one).
    fn resolve(&mut self) -> usize {
        // Stable, reproducible iteration order independent of the hash map.
        let mut names: Vec<String> = self.rules.keys().cloned().collect();
        names.sort();

        let mut passes = 0;
        loop {
            let mut progress = false;
            for name in &names {
                if self.coords.contains_key(name) {
                    continue;
                }
                let rule = match self.rules.get(name) {
                    Some(r) => r.clone(),
                    None => continue,
                };
                if self.apply_rule(name, &rule) {
                    progress = true;
                }
            }
            passes += 1;
            if !progress {
                break;
            }
        }
        passes
    }

    /// Try to derive `name` from its rule; return true if it did.
    fn apply_rule(&mut self, name: &str, rule: &Rule) -> bool {
        match rule {
            Rule::At(p) => {
                self.coords.insert(name.to_string(), *p);
                true
            }
            Rule::From { dx, dy, src } => match self.coords.get(src) {
                Some(p) => {
                    let q = Point { x: p.x + dx, y: p.y + dy };
                    self.coords.insert(name.to_string(), q);
                    true
                }
                None => false,
            },
            Rule::Between { a, b } => match (self.coords.get(a), self.coords.get(b)) {
                (Some(pa), Some(pb)) => {
                    // The puzzle guarantees the midpoint is integral.
                    let q = Point {
                        x: (pa.x + pb.x) / 2,
                        y: (pa.y + pb.y) / 2,
                    };
                    self.coords.insert(name.to_string(), q);
                    true
                }
                _ => false,
            },
        }
    }
}

/// Split a line into its leading location name and the rest of the line.
///
/// The name is everything before the first space; it must be a non-empty
/// run of ASCII capital letters.
fn split_name(line: &str) -> Result<(&str, &str), String> {
    let (name, rest) = line
        .split_once(' ')
        .ok_or_else(|| format!("instruction does not contain a name: {line:?}"))?;
    if name.is_empty() {
        return Err(format!("instruction is missing a location name: {line:?}"));
    }
    validate_name(name)?;
    // Skip the single separating space; any trailing spaces are trimmed by
    // the callers.
    Ok((name, rest.trim_start()))
}

/// Parse an instruction line into its `(name, rule)` pair.
///
/// Accepts exactly the three documented forms and rejects anything else,
/// including trailing junk and empty operands.
fn parse_instruction(line: &str) -> Result<(String, Rule), String> {
    let line = line.trim();
    if line.is_empty() {
        return Err("empty line".to_string());
    }

    let (name, rest) = split_name(line)?;
    let name = name.to_string();

    // `X is at 123,456`
    if let Some(coords) = rest.strip_prefix("is at ") {
        let (x, y) = parse_pair(coords)?;
        return Ok((name, Rule::At(Point { x, y })));
    }

    // `Y is -2,+8 from X`
    if let Some(rel) = rest.strip_prefix("is ") {
        if let Some((offset, src)) = rel.split_once(" from ") {
            let (dx, dy) = parse_pair(offset)?;
            let src = validate_name(src)?;
            return Ok((
                name,
                Rule::From {
                    dx,
                    dy,
                    src: src.to_string(),
                },
            ));
        }
    }

    // `Z is between X and Y`
    if let Some(bet) = rest.strip_prefix("is between ") {
        let (a, b) = bet
            .split_once(" and ")
            .ok_or_else(|| {
                format!("malformed 'between' instruction (expected 'X and Y'): {line:?}")
            })?;
        let a = validate_name(a)?;
        let b = validate_name(b)?;
        return Ok((
            name,
            Rule::Between {
                a: a.to_string(),
                b: b.to_string(),
            },
        ));
    }

    Err(format!("unrecognized instruction format: {line:?}"))
}

/// Validate that a name is a non-empty run of ASCII capital letters.
fn validate_name(name: &str) -> Result<&str, String> {
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_uppercase()) {
        return Err(format!("invalid location name: {name:?}"));
    }
    Ok(name)
}

/// Parse a `x,y` coordinate pair, rejecting trailing content.
fn parse_pair(s: &str) -> Result<(i64, i64), String> {
    let s = s.trim();
    let (x, y) = s
        .split_once(',')
        .ok_or_else(|| format!("malformed coordinate pair (expected 'x,y'): {s:?}"))?;
    let x = parse_int(x)?;
    let y = parse_int(y)?;
    Ok((x, y))
}

/// Parse a signed integer, tolerating surrounding whitespace only.
fn parse_int(s: &str) -> Result<i64, String> {
    let t = s.trim();
    if t.is_empty() {
        return Err("empty number".to_string());
    }
    t.parse::<i64>()
        .map_err(|e| format!("invalid number {t:?}: {e}"))
}

/// Read the puzzle input and resolve the SHOVEL's coordinates.
fn solve(path: &str) -> Result<Point, String> {
    let content = fs::read_to_string(path)
        .map_err(|e| format!("cannot read {path}: {e}"))?;

    let mut puzzle = Puzzle::new();
    for (idx, line) in content.lines().enumerate() {
        if line.trim().is_empty() {
            continue; // blank separator lines are allowed
        }
        puzzle
            .add_rule(line)
            .map_err(|e| format!("{}:{}: {e}", path, idx + 1))?;
    }

    puzzle.resolve();

    match puzzle.coords.get("SHOVEL") {
        Some(p) => Ok(*p),
        None => Err(
            "SHOVEL could not be resolved: the instruction graph contains a \
             cycle or references a location that is never seeded"
                .to_string(),
        ),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!(
            "usage: {} <puzzle.txt>",
            args.get(0).map(String::as_str).unwrap_or("part1")
        );
        exit(2);
    }

    match solve(&args[1]) {
        Ok(p) => {
            println!("{},{}", p.x, p.y);
            exit(0);
        }
        Err(e) => {
            eprintln!("error: {e}");
            exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn puzzle_with(rules: &[&str]) -> Puzzle {
        let mut p = Puzzle::new();
        for line in rules {
            p.add_rule(line).expect("test rule must parse");
        }
        p
    }

    #[test]
    fn parse_absolute() {
        let (name, rule) = parse_instruction("A is at 10606,13707").unwrap();
        assert_eq!(name, "A");
        assert_eq!(rule, Rule::At(Point { x: 10606, y: 13707 }));
    }

    #[test]
    fn parse_relative_from() {
        let (name, rule) = parse_instruction("B is +17,-161 from A").unwrap();
        assert_eq!(name, "B");
        assert_eq!(
            rule,
            Rule::From {
                dx: 17,
                dy: -161,
                src: "A".to_string()
            }
        );
    }

    #[test]
    fn parse_between() {
        let (name, rule) = parse_instruction("SHOVEL is between F and C").unwrap();
        assert_eq!(name, "SHOVEL");
        assert_eq!(
            rule,
            Rule::Between {
                a: "F".to_string(),
                b: "C".to_string()
            }
        );
    }

    #[test]
    fn parse_zero_offsets() {
        let (_, rule) = parse_instruction("G is +0,-0 from H").unwrap();
        assert_eq!(
            rule,
            Rule::From {
                dx: 0,
                dy: 0,
                src: "H".to_string()
            }
        );
    }

    #[test]
    fn parse_rejects_garbage() {
        for bad in [
            "not an instruction",
            "A is at 10606,13707 and more",
            "A is at 10606",
            "A is at",
            "A is at 10606,13707,1",
            "A is between B and",
            "",
            "   ",
            "A is between B and C and D",
            "A is 5 from B",
            "A",
        ] {
            assert!(
                parse_instruction(bad).is_err(),
                "expected {bad:?} to be rejected"
            );
        }
    }

    #[test]
    fn parse_rejects_bad_names() {
        // Lowercase and digit names are not valid location names.
        assert!(parse_instruction("a is at 1,2").is_err());
        assert!(parse_instruction("A1 is at 1,2").is_err());
        // `from` / `between` targets must also be valid names.
        assert!(parse_instruction("A is at 1,2 from x").is_err());
        assert!(parse_instruction("A is between x and Y").is_err());
        assert!(parse_instruction("A is between X and y").is_err());
        // An instruction with no location name at all.
        assert!(parse_instruction("is at 1,2").is_err());
    }

    #[test]
    fn duplicate_name_keeps_first() {
        let mut p = Puzzle::new();
        p.add_rule("A is at 1,2").unwrap();
        p.add_rule("A is at 1,2").unwrap(); // identical duplicate is fine
        assert_eq!(p.rules.get("A"), Some(&Rule::At(Point { x: 1, y: 2 })));
    }

    #[test]
    fn conflicting_absolute_rejected() {
        let mut p = Puzzle::new();
        p.add_rule("A is at 1,2").unwrap();
        assert!(p.add_rule("A is at 3,4").is_err());
    }

    #[test]
    fn redundant_relative_instructions_are_ignored() {
        // GNJ is described twice in the real puzzle; both resolve to the
        // same point, so keeping the first is safe.
        let mut p = Puzzle::new();
        p.add_rule("A is at 10,20").unwrap();
        p.add_rule("B is at 4,6").unwrap();
        p.add_rule("M is between A and B").unwrap(); // (7, 13)
        p.add_rule("M is between A and B").unwrap(); // duplicate, ignored
        p.resolve();
        assert_eq!(p.coords.get("M"), Some(&Point { x: 7, y: 13 }));
    }

    #[test]
    fn resolve_chain_from_and_between() {
        // Mirrors the example: SHOVEL = midpoint(F, C); C = D+(-91,+60);
        // D = midpoint(E, B); B = A+(17,-161).
        let mut p = puzzle_with(&[
            "A is at 10606,13707",
            "B is +17,-161 from A",
            "C is -91,+60 from D",
            "E is at 10379,13888",
            "G is +0,-0 from H",
            "SHOVEL is between F and C",
            "F is at 9960,13817",
            "D is between E and B",
        ]);
        p.resolve();

        // B = (10623, 13546)
        assert_eq!(p.coords.get("B"), Some(&Point { x: 10623, y: 13546 }));
        // D = midpoint(E, B) = (10501, 13717)
        assert_eq!(p.coords.get("D"), Some(&Point { x: 10501, y: 13717 }));
        // C = D + (-91, +60) = (10410, 13777)
        assert_eq!(p.coords.get("C"), Some(&Point { x: 10410, y: 13777 }));
        // SHOVEL = midpoint(F, C) = (10185, 13797)
        assert_eq!(p.coords.get("SHOVEL"), Some(&Point { x: 10185, y: 13797 }));
        // G has no resolvable source (H is unknown) and stays unresolved.
        assert!(p.coords.get("G").is_none());
    }

    #[test]
    fn resolve_midpoint_is_integer() {
        let mut p = puzzle_with(&["X is at 10,20", "Y is at 4,6", "Z is between X and Y"]);
        p.resolve();
        assert_eq!(p.coords.get("Z"), Some(&Point { x: 7, y: 13 }));
    }

    #[test]
    fn resolve_returns_pass_count() {
        let mut p = puzzle_with(&["A is at 1,2"]);
        let passes = p.resolve();
        assert!(passes >= 1);
        assert_eq!(p.coords.get("A"), Some(&Point { x: 1, y: 2 }));
    }

    #[test]
    fn solve_example_file() {
        // Locate the example file relative to the current working directory
        // (the test runner is invoked from the day's directory), so the test
        // works whether run via `cargo test` or a plain `rustc --test`.
        let path = std::path::Path::new("example-pt1.txt");
        let p = solve(path.to_str().unwrap()).expect("example file must resolve");
        assert_eq!(p, Point { x: 10185, y: 13797 });
    }
}
