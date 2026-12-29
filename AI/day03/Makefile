.PHONY: all build test run clean

# Compiler flags for Swift
SWIFT_FLAGS = -O

# Default target
all: build test

# Build the main executable
build:
	@echo "Building part1..."
	@swiftc $(SWIFT_FLAGS) -o part1 core.swift part1.swift

# Run tests
test: build
	@echo "Running tests..."
	@swiftc $(SWIFT_FLAGS) -o part1-test core.swift part1-test.swift
	@./part1-test

# Run the main program
run: build
	@echo "Running part1..."
	@./part1

# Clean build artifacts
clean:
	@echo "Cleaning..."
	@rm -f part1 part1-test

# Help target
help:
	@echo "Available targets:"
	@echo "  all   - Build and test (default)"
	@echo "  build - Build the main executable"
	@echo "  test  - Run tests"
	@echo "  run   - Run the main program"
	@echo "  clean - Remove build artifacts"
	@echo "  help  - Show this help message"