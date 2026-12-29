# Day 4: Perilous Pier - Solution Summary

## Problem Overview

The barcode printer charges per instruction, not per barcode length. To produce a barcode, the printer repeats a sequence of instructions until the barcode's length is reached. The goal is to find the **shortest instruction sequence** that reproduces every known color.

### Part 1
Each line in the input is a separate barcode. Colors are: r/o/y/g/b/v, with '?' for damaged/unreadable positions. Find the minimum instructions for each barcode and sum them.

### Part 2
The entire document is ONE very long barcode (newlines are noise). Concatenate all lines by removing newlines, then find the minimum instruction sequence for the combined barcode.

## Algorithm

For a barcode of length n, the fewest instructions is the **smallest k** such that every known color falling in the same slot (i % k) is identical. The '?' positions can take any color, so they never constrain the answer.

**Approach:**
1. For each candidate period k (from 1 to n):
   - Track the first known color seen in each slot (i % k)
   - If a slot has conflicting colors, k doesn't work
   - If all slots are consistent, k is the answer
2. Return the smallest valid k

**Complexity:** O(n²) per barcode, where n is the barcode length.

## Files Created

### Part 1 (previously completed)
- `part1.goose` - Solution for part 1
- `part1-test1.txt` through `part1-test4.txt` - Test inputs
- `part1-test1-res.txt` through `part1-test4-res.txt` - Expected outputs

### Part 2 (newly completed)
- `part2.goose` - Solution for part 2
- `part2-test1.txt` through `part2-test4.txt` - Test inputs
- `part2-test1-res.txt` through `part2-test4-res.txt` - Expected outputs
- `Makefile` - Updated to build and test both parts

## Test Cases

### Part 1 Tests
- **test1**: Example from puzzle statement → 16
- **test2**: Single-line patterns → 7
- **test3**: Simple patterns → 3
- **test4**: Alternating patterns → 6

### Part 2 Tests
- **test1**: Example from puzzle (14 lines concatenated) → 16
- **test2**: Single barcode "rgb" → 3
- **test3**: Three separate lines "r\ng\nb" → 3 (concatenated as "rgb")
- **test4**: Three '?' lines → 1

## Verification

All tests pass:
```bash
make test
```

Final answers:
- **Part 1**: 8029
- **Part 2**: 1605

## Build & Run

```bash
# Build both parts
make

# Run on puzzle input
make run

# Run tests
make test

# Clean build artifacts
make clean
```

## Best Practices Applied

1. **Clear documentation** - Algorithm explained in comments
2. **Input validation** - Graceful error handling with `guard ... else`
3. **Whitespace handling** - CR/LF stripped via byte filtering
4. **Memory efficiency** - Grow-only arrays sized appropriately
5. **Portable Makefile** - Uses goose from PATH with fallback
6. **Comprehensive tests** - Cover edge cases and puzzle examples
7. **Consistent style** - Both parts follow same patterns and conventions

## Implementation Notes

The part2 solution reuses the same `min_instructions` algorithm from part1, but applies it to the concatenated barcode instead of individual lines. The concatenation strips all newlines and carriage returns, creating one continuous barcode from the entire document.

Both solutions handle:
- Empty input gracefully
- Whitespace and CR/LF normalization
- Bounds-safe array indexing
- Efficient O(n²) period finding