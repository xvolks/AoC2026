SHELL := /bin/bash

part1: part1.c common.c main.c
	cc -o day02 part1.c common.c main.c

debug-part1: part1.c common.c main.c
	cc -g -O0 -o day02 part1.c common.c main.c

run-part1: part1
	./day02 puzzle.txt

test-part1: part1
	@[[ $$(./day02 ./part1-test1.txt) == "Distance: 16" ]] || echo "Error computing ./part1-test1.txt: $$(./day02 ./part1-test1.txt) expecting 16 "
	@[[ $$(./day02 ./part1-test2.txt) == "Distance: 11" ]] || echo "Error computing ./part1-test2.txt: $$(./day02 ./part1-test2.txt) expecting 11 "
	@[[ $$(./day02 ./part1-test3.txt) == "Distance: 30" ]] || echo "Error computing ./part1-test3.txt: $$(./day02 ./part1-test3.txt) expecting 30 "
	@[[ $$(./day02 ./part1-test4.txt) == "Distance: 35" ]] || echo "Error computing ./part1-test4.txt: $$(./day02 ./part1-test4.txt) expecting 35 "


all: part1.c part2.c common.c main.c
	cc -o day02 part1.c part2.c common.c main.c

debug: part1.c part2.c common.c main.c
	cc -g -O0 -o day02 part1.c common.c part2.c main.c

run: all
	./day02 puzzle.txt
