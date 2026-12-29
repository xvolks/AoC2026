# Day 4: Perilous Pier (Goose)
#
# Targets:
#   make          build both part1 and part2 executables
#   make run      build and run against puzzle.txt (the real input)
#   make test     build and run the test cases, comparing to expected output
#   make clean    remove the built executables and any build artifacts

SHELL := /bin/bash

# The Goose compiler. Use the one on PATH if present, otherwise fall back to
# the local source build. Override with `make GOOSE=/path/to/goose ...`.
GOOSE ?= $(shell command -v goose 2>/dev/null || echo /Users/mdenty/Documents/github/goose/build/goose)

PART1 := part1
PART2 := part2

.PHONY: all run test clean

all: $(PART1) $(PART2)

$(PART1): part1.goose
	$(GOOSE) build part1.goose

$(PART2): part2.goose
	$(GOOSE) build part2.goose

run: $(PART1) $(PART2)
	@echo "part1:"
	@./$(PART1) puzzle.txt
	@echo "part2:"
	@./$(PART2) puzzle.txt

test: $(PART1) $(PART2)
	@fail=0; \
	for n in 1 2 3 4; do \
		input=part1-test$$n.txt; \
		expected=part1-test$$n-res.txt; \
		got=$$(./$(PART1) $$input); \
		want=$$(cat $$expected); \
		if [[ "$$got" == "$$want" ]]; then \
			echo "ok   part1 $$input -> $$got"; \
		else \
			echo "FAIL part1 $$input -> got '$$got', want '$$want'"; \
			fail=1; \
		fi; \
	done; \
	for n in 1 2 3 4; do \
		input=part2-test$$n.txt; \
		expected=part2-test$$n-res.txt; \
		got=$$(./$(PART2) $$input); \
		want=$$(cat $$expected); \
		if [[ "$$got" == "$$want" ]]; then \
			echo "ok   part2 $$input -> $$got"; \
		else \
			echo "FAIL part2 $$input -> got '$$got', want '$$want'"; \
			fail=1; \
		fi; \
	done; \
	if [[ $$fail -ne 0 ]]; then exit 1; fi; \
	echo "all tests passed"

clean:
	rm -f $(PART1) $(PART2) part1.c part2.c part1.o part2.o
	rm -rf .goose