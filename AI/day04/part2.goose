// Day 4: Perilous Pier -- Part 2 (Goose)
//
// The document that part 1 treated as a list of barcodes is actually ONE very
// long barcode: the newlines were just noise. Removing every newline leaves a
// single barcode, and the cost of reprinting it is the length of the shortest
// instruction sequence the printer can repeat to produce it.
//
// A sequence of length k reproduces the barcode exactly when, for every known
// colour at position i, the instruction at position (i % k) is that same
// colour. The unreadable '?' positions can take any colour, so they never
// constrain the answer. The fewest instructions is therefore the smallest k
// for which all known colours that fall in the same slot (same i % k) agree.
//
// This is the same rule as part 1, applied to the whole concatenated barcode
// instead of to each line in turn.
//
// Build and run (from this directory):
//   goose build part2.goose && ./part2 [puzzle.txt]
// Run the tests with `make test`.

import std;
import os;

// The fewest instructions that reproduce `barcode`, i.e. the smallest k such
// that every known colour in the same slot (same position % k) is identical.
// k is always at least 1 (a single instruction repeated) and at most the
// barcode length (the whole barcode is its own instruction sequence).
fn min_instructions(barcode: u8[:]) -> i64 {
    let n = barcode.len;
    if n == 0 { return 0; }
    for k in 1..n + 1 {
        // Walk the barcode tracking, per slot, the first known colour seen.
        // A conflict means this k cannot be the period; try the next one.
        var slots: u8[>..] = [];        // slot -> colour, 0 == "no colour yet"
        for i in 0..n { slots.push(0); }
        var ok = true;
        for i in 0..n {
            let c = barcode[i];
            if c != '?' {
                let slot = i % k;
                if slots[slot] != 0 {
                    if slots[slot] != c { ok = false; break; }
                } else {
                    slots[slot] = c;
                }
            }
        }
        if ok { return k; }
    }
    // Unreachable: k == n always works (each position is its own slot).
    return n;
}

// The fewest instructions needed to reprint the entire concatenated barcode.
fn solve(text: u8[:]) -> i64 {
    // Concatenate all bytes, stripping newlines, then find the period.
    var barcode: u8[>..] = [];
    for i in 0..text.len {
        let c = text[i];
        if c != '\n' && c != '\r' { barcode.push(c); }
    }
    return min_instructions(barcode);
}

fn main() {
    var path: u8[>..] = [];
    if arg_count() > 1 { arg(1, path); } else { path.append("puzzle.txt"); }
    var text: u8[>..] = [];
    guard read_file(path, text) else {
        print("cannot read ", path);
        exit(1);
    }
    print(solve(text));
}