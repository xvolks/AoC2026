#!/usr/bin/env bash
# Integration tests for part2 (Lava Flows — giant X coordinates).
set -euo pipefail

DIR="$(cd "$(dirname "$0")" && pwd)"
BIN="$DIR/part2"

pass=0
fail=0

check() {
    local name="$1"
    local expected="$2"
    local actual="$3"
    if [ "$expected" = "$actual" ]; then
        echo "PASS: $name"
        pass=$((pass + 1))
    else
        echo "FAIL: $name"
        echo "  expected: $expected"
        echo "  actual:   $actual"
        fail=$((fail + 1))
    fi
}

# Test 1: Puzzle input produces the correct X coordinates.
out=$("$BIN" "$DIR/puzzle.txt" 2>&1)
check "puzzle X coordinates" "17808,14704" "$out"

# Test 2: Example input (no X) should fail with exit code 1.
if "$BIN" "$DIR/example-pt1.txt" >/dev/null 2>&1; then
    echo "FAIL: example should fail (no X)"
    fail=$((fail + 1))
else
    echo "PASS: example fails as expected"
    pass=$((pass + 1))
fi

# Test 3: Missing file should fail with exit code 1.
if "$BIN" "$DIR/nonexistent.txt" >/dev/null 2>&1; then
    echo "FAIL: missing file should fail"
    fail=$((fail + 1))
else
    echo "PASS: missing file fails as expected"
    pass=$((pass + 1))
fi

# Test 4: Wrong number of arguments should exit with code 2.
if "$BIN" >/dev/null 2>&1; then
    echo "FAIL: no args should exit 2"
    fail=$((fail + 1))
else
    rc=$?
    if [ "$rc" -eq 2 ]; then
        echo "PASS: no args exits with code 2"
        pass=$((pass + 1))
    else
        echo "FAIL: no args exit code is $rc, expected 2"
        fail=$((fail + 1))
    fi
fi

echo ""
echo "Results: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
