#!/bin/bash

# Test script for Day 2 Part 2
# Expected results from part2.md:
# - rybryb -> 32
# - vrvbvg -> 33
# - groovyyoyo -> 55
# - roygbvroygbvroygbv -> 103

set -e

if [ ! -f ./part2 ]; then
    echo "Error: part2 not found. Run 'make' first."
    exit 1
fi

echo "Testing part2 solution..."
echo ""

# Test 1: rybryb - Expected: 32
echo "Test 1: part2-test1.txt (rybryb) - Expected: 32"
result1=$(./part2 part2-test1.txt)
echo "Result: $result1"
if [ "$result1" != "32" ]; then
    echo "FAIL: Expected 32, got $result1"
    exit 1
fi
echo "PASS"

# Test 2: vrvbvg - Expected: 33
echo ""
echo "Test 2: part2-test2.txt (vrvbvg) - Expected: 33"
result2=$(./part2 part2-test2.txt)
echo "Result: $result2"
if [ "$result2" != "33" ]; then
    echo "FAIL: Expected 33, got $result2"
    exit 1
fi
echo "PASS"

# Test 3: groovyyoyo - Expected: 55
echo ""
echo "Test 3: part2-test3.txt (groovyyoyo) - Expected: 55"
result3=$(./part2 part2-test3.txt)
echo "Result: $result3"
if [ "$result3" != "55" ]; then
    echo "FAIL: Expected 55, got $result3"
    exit 1
fi
echo "PASS"

# Test 4: roygbvroygbvroygbv - Expected: 103
echo ""
echo "Test 4: part2-test4.txt (roygbvroygbvroygbv) - Expected: 103"
result4=$(./part2 part2-test4.txt)
echo "Result: $result4"
if [ "$result4" != "103" ]; then
    echo "FAIL: Expected 103, got $result4"
    exit 1
fi
echo "PASS"

echo ""
echo "All Part 2 tests passed!"