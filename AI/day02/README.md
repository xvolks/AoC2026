# Day 2: Fulminating Farmland - Part 1 Solution

## Problem Description

A robot follows waypoints in a repeating pattern of 6 colors: **red** (r), **orange** (o), **yellow** (y), **green** (g), **blue** (b), and **violet** (v).

The robot starts at a red waypoint. Given a program of color instructions, calculate the total distance traveled.

## Solution

### Files

- `part1.c` - Main C solution
- `Makefile` - Build configuration
- `test_part1.sh` - Test script
- `part1-test1.txt` through `part1-test4.txt` - Test inputs

### Building

```bash
make
```

This compiles `part1.c` into the `part1` executable.

### Running

```bash
./part1 <program_file>
```

Example:
```bash
./part1 part1-test2.txt
```

### Testing

```bash
make test
```

This runs all test cases and verifies expected outputs:
- `roygbv` → 11
- `vbgyor` → 30
- `vvvvvv` → 35

### Solution to Puzzle

To solve the actual puzzle input:
```bash
./part1 puzzle.txt
```

## Algorithm

The robot follows a pattern: r, o, y, g, b, v (repeating every 6 positions)

- Starting position: red (index 0)
- For each instruction, calculate distance to next waypoint of that color
- If current color equals target color, distance is 6 (full cycle)
- Otherwise, distance is `(target - current + 6) % 6`

## Complexity

- Time: O(n) where n is the length of the program
- Space: O(1) - only tracks current position and total distance