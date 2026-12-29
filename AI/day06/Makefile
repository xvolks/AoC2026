CXX = g++
CXXFLAGS = -std=c++17 -Wall -Wextra -Wpedantic -O2

TARGETS = part1

all: $(TARGETS)

part1: part1.cpp
	$(CXX) $(CXXFLAGS) -o part1 part1.cpp

test: part1
	@echo "Running tests..."
	@./test_part1.sh

run: part1
	@./part1 puzzle.txt

clean:
	rm -f $(TARGETS)
	rm -f *.o

.PHONY: all test run clean