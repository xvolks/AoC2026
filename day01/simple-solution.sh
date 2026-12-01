#!/usr/bin/env bash

echo -n "Part 1: "
v=1; for n in $(sort puzzle.txt | uniq -c | sort -r| head -n 3 | awk '{print $2}'); do ((v *= n  )); done; echo $v
echo -n "Part 2: "
v=1; for n in $(sort puzzle.txt | uniq -c | sort   | head -n 3 | awk '{print $2}'); do ((v *= n  )); done; echo $v
