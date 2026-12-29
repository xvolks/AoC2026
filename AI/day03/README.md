# Day 3: Foggy Forest - Tree Square Counter

This solution counts the number of grid-aligned squares where all four corners contain trees.

## Problem

Given a grid of trees (#) and ground (.), count how many times four trees occur at the four corners of a grid-aligned square. A square is valid if:
- All four corners contain trees
- The square is aligned to the grid (not rotated)
- The width equals the height (it's a perfect square)

## Solution

The algorithm works by:
1. Finding all pairs of trees in the same row (potential top corners of squares)
2. For each pair, calculating the width between them
3. Checking if there's a matching bottom pair of trees at the same columns, exactly 'width' rows below
4. Counting all valid squares found

## Files

- `core.swift` - Core logic with Grid and SquareCounter classes
- `part1.swift` - Main entry point that loads and processes the puzzle
- `part1-test.swift` - Comprehensive test suite
- `Makefile` - Build system

## Building and Running

```bash
# Build the project
make build

# Run tests
make test

# Run the solution
make run

# Clean build artifacts
make clean

# Show all available targets
make help
```

## Performance

The solution uses an optimized approach with:
- Efficient tree position collection
- Pair-based checking to avoid redundant calculations
- Early termination when bounds are exceeded

## Test Coverage

The test suite includes:
- All example cases from the puzzle description
- Edge cases (empty grids, invalid formats)
- Validation of grid parsing
- Verification that optimized and standard versions match

## Security Practices

- Input validation: Grid format is validated before processing
- Bounds checking: All array accesses are bounds-checked
- Error handling: Proper error propagation for invalid inputs
- No external dependencies: Pure Swift implementation