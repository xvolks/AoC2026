CC = gcc
CFLAGS = -Wall -Wextra -Wpedantic -std=c11 -O2

TARGETS = part1 part2

all: $(TARGETS)

part1: part1.c
	$(CC) $(CFLAGS) -o part1 part1.c

part2: part2.c
	$(CC) $(CFLAGS) -o part2 part2.c

test: $(TARGETS)
	@echo "Running Part 1 tests..."
	@./test_part1.sh
	@echo ""
	@echo "Running Part 2 tests..."
	@./test_part2.sh

clean:
	rm -f $(TARGETS)
	rm -f *.o

.PHONY: all test clean