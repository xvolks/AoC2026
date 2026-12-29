.PHONY: all build test run clean test1 test2 run1 run2

# Compiler flags for Swift
SWIFT_FLAGS = -O

# Default target
all: build test

# Build the main executables
build: build1 build2

build1:
	@echo "Building part1..."
	@swiftc $(SWIFT_FLAGS) -o part1 core.swift part1.swift

build2:
	@echo "Building part2..."
	@swiftc $(SWIFT_FLAGS) -o part2 core.swift part2.swift

# Run tests
test: test1 test2

test1: build1
	@echo "Running part1 tests..."
	@swiftc $(SWIFT_FLAGS) -o part1-test core.swift part1-test.swift
	@./part1-test

test2: build2
	@echo "Running part2 tests..."
	@swiftc $(SWIFT_FLAGS) -o part2-test core.swift part2-test.swift
	@./part2-test

# Run the main programs
run: run1 run2

run1: build1
	@echo "Running part1..."
	@./part1

run2: build2
	@echo "Running part2..."
	@./part2

# Clean build artifacts
clean:
	@echo "Cleaning..."
	@rm -f part1 part2 part1-test part2-test

# Help target
help:
	@echo "Available targets:"
	@echo "  all    - Build and test all parts (default)"
	@echo "  build  - Build both executables"
	@echo "  test   - Run all tests"
	@echo "  run    - Run both main programs"
	@echo "  build1 - Build part1 only"
	@echo "  build2 - Build part2 only"
	@echo "  test1  - Run part1 tests"
	@echo "  test2  - Run part2 tests"
	@echo "  run1   - Run part1 program"
	@echo "  run2   - Run part2 program"
	@echo "  clean  - Remove build artifacts"
	@echo "  help   - Show this help message"