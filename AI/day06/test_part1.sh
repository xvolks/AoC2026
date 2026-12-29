#!/bin/bash
set -euo pipefail

PASS=0
FAIL=0

check() {
    local desc="$1"
    local expected="$2"
    local actual="$3"
    if [ "$expected" = "$actual" ]; then
        echo "PASS: $desc"
        PASS=$((PASS + 1))
    else
        echo "FAIL: $desc (expected '$expected', got '$actual')"
        FAIL=$((FAIL + 1))
    fi
}

# Test 1: Example input should produce 6
result=$(./part1 example-pt1.txt 2>&1)
check "Example input" "6" "$result"

# Test 2: Puzzle input should produce 1655
result=$(./part1 puzzle.txt 2>&1)
check "Puzzle input" "1655" "$result"

echo ""
echo "Results: $PASS passed, $FAIL failed"

if [ "$FAIL" -gt 0 ]; then
    exit 1
fi