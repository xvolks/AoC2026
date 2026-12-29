CXX = g++
CXXFLAGS = -std=c++17 -Wall -Wextra -Wpedantic -O2

TARGETS = part1 part2

all: $(TARGETS)

part1: part1.cpp
	$(CXX) $(CXXFLAGS) -o part1 part1.cpp

part2: part2.cpp
	$(CXX) $(CXXFLAGS) -o part2 part2.cpp

test: $(TARGETS)
	@echo "Running Part 1 tests..."
	@./test_part1.sh
	@echo ""
	@echo "Running Part 2 tests..."
	@./test_part2.sh

run: part1 part2
	@echo "Part 1:"
	@./part1 puzzle.txt
	@echo "Part 2:"
	@./part2 puzzle.txt

clean:
	rm -f $(TARGETS)
	rm -f *.o

.PHONY: all test run clean