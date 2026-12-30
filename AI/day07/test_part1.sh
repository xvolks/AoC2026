#!/usr/bin/env bash
# Integration tests for Day 7 part 1 (Lava Flows).
#
# Verifies that the built binary reproduces the example answer from the
# puzzle description (10185,13797) and that it solves the real puzzle
# input. Expects the `part1` binary to already be built.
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

if [ ! -x ./part1 ]; then
    echo "ERROR: ./part1 not built; run 'make build' first."
    exit 1
fi

# Test 1: The example input from the puzzle description resolves SHOVEL to
# 10185,13797.
result=$(./part1 example-pt1.txt 2>&1)
check "Example input" "10185,13797" "$result"

# Test 2: The real puzzle input resolves SHOVEL.
result=$(./part1 puzzle.txt 2>&1)
check "Puzzle input" "16372,16681" "$result"

# Test 3: A malformed instruction must be rejected with a non-zero status.
printf 'A is at 1,2\nnot a valid instruction\n' > /tmp/day07-bad.txt
if ./part1 /tmp/day07-bad.txt >/dev/null 2>&1; then
    echo "FAIL: malformed input should exit non-zero"
    FAIL=$((FAIL + 1))
else
    echo "PASS: malformed input rejected"
    PASS=$((PASS + 1))
fi
rm -f /tmp/day07-bad.txt

# Test 4: Missing file must be reported with a non-zero status.
if ./part1 /no/such/file.txt >/dev/null 2>&1; then
    echo "FAIL: missing file should exit non-zero"
    FAIL=$((FAIL + 1))
else
    echo "PASS: missing file reported"
    PASS=$((PASS + 1))
fi

echo ""
echo "Results: $PASS passed, $FAIL failed"

if [ "$FAIL" -gt 0 ]; then
    exit 1
fi
