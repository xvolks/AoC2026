# Advent of Code 2026 — Day 7: Lava Flows
#
# Build and run the Rust solutions. Mirrors the layout of the other days:
#   make          build both part1 and part2 binaries
#   make test     build + run unit tests and integration tests for both parts
#   make run      build + run both parts against puzzle.txt
#   make clean    remove build artifacts

RUSTC = rustc
RUSTFLAGS = --edition 2021
RELEASE_FLAGS = -O

.PHONY: all build test run clean test-part1 test-part2

all: build

build: part1 part2

part1: part1.rs
	$(RUSTC) $(RUSTFLAGS) $(RELEASE_FLAGS) -o part1 part1.rs

part2: part2.rs
	$(RUSTC) $(RUSTFLAGS) $(RELEASE_FLAGS) -o part2 part2.rs

test: test-part1 test-part2

test-part1: part1
	@echo "=== Part 1 unit tests ==="
	@$(RUSTC) $(RUSTFLAGS) --test -o part1-tests part1.rs
	@./part1-tests
	@rm -f part1-tests
	@echo ""
	@echo "=== Part 1 integration tests ==="
	@./test_part1.sh

test-part2: part2
	@echo "=== Part 2 unit tests ==="
	@$(RUSTC) $(RUSTFLAGS) --test -o part2-tests part2.rs
	@./part2-tests
	@rm -f part2-tests
	@echo ""
	@echo "=== Part 2 integration tests ==="
	@./test_part2.sh

run: part1 part2
	@echo "Part 1 (SHOVEL):"
	@./part1 puzzle.txt
	@echo "Part 2 (X):"
	@./part2 puzzle.txt

clean:
	rm -f part1 part2 part1-tests part2-tests
