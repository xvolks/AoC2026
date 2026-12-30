# Advent of Code 2026 — Day 7: Lava Flows (part 1)
#
# Build and run the Rust solution. Mirrors the layout of the other days:
#   make          build the part1 binary
#   make test     build + run the built-in unit tests and the integration tests
#   make run      build + run against puzzle.txt
#   make clean    remove build artifacts

RUSTC = rustc
RUSTFLAGS = --edition 2021
RELEASE_FLAGS = -O

TARGET = part1

.PHONY: all build test run clean

all: build

build: $(TARGET)

$(TARGET): part1.rs
	$(RUSTC) $(RUSTFLAGS) $(RELEASE_FLAGS) -o $(TARGET) part1.rs

# Build and run the built-in unit tests (compiled with --test) plus the
# integration tests that check the example and puzzle answers.
test: $(TARGET)
	@echo "Running unit tests..."
	@$(RUSTC) $(RUSTFLAGS) --test -o part1-tests part1.rs
	@./part1-tests
	@echo ""
	@echo "Running integration tests..."
	@./test_part1.sh
	@rm -f part1-tests

# Run the solver against the real puzzle input.
run: $(TARGET)
	@echo "Part 1:"
	@./$(TARGET) puzzle.txt

clean:
	rm -f $(TARGET) part1-tests
