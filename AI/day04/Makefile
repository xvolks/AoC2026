# Day 4: Perilous Pier -- Part 1 (Goose)
#
# Targets:
#   make          build the part1 executable
#   make run      build and run against puzzle.txt (the real input)
#   make test     build and run the test cases, comparing to expected output
#   make clean    remove the built executable and any build artifacts

SHELL := /bin/bash

# The Goose compiler. Use the one on PATH if present, otherwise fall back to
# the local source build. Override with `make GOOSE=/path/to/goose ...`.
GOOSE ?= $(shell command -v goose 2>/dev/null || echo /Users/mdenty/Documents/github/goose/build/goose)

PART1 := part1
SRC   := part1.goose

.PHONY: all run test clean

all: $(PART1)

$(PART1): $(SRC)
	$(GOOSE) build $(SRC)

run: $(PART1)
	./$(PART1) puzzle.txt

test: $(PART1)
	@fail=0; \
	for n in 1 2 3 4; do \
		input=part1-test$$n.txt; \
		expected=part1-test$$n-res.txt; \
		got=$$(./$(PART1) $$input); \
		want=$$(cat $$expected); \
		if [[ "$$got" == "$$want" ]]; then \
			echo "ok   $$input -> $$got"; \
		else \
			echo "FAIL $$input -> got '$$got', want '$$want'"; \
			fail=1; \
		fi; \
	done; \
	if [[ $$fail -ne 0 ]]; then exit 1; fi; \
	echo "all tests passed"

clean:
	rm -f $(PART1) $(PART1).c part1.o
	rm -rf .goose
