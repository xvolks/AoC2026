#!/bin/bash

# Test script for Day 2 Part 1
# Expected results from part1.md:
# - oygbvroygbvroygb -> test1.txt (should calculate based on example)
# - roygbv -> 11
# - vbgyor -> 30
# - vvvvvv -> 35

set -e

if [ ! -f ./part1 ]; then
    echo "Error: part1 not found. Run 'make' first."
    exit 1
fi

echo "Testing part1 solution..."
echo ""

# Test with the provided test files
echo "Test 1: part1-test1.txt (oygbvroygbvroygb)"
result1=$(./part1 part1-test1.txt)
echo "Result: $result1"

echo ""
echo "Test 2: part1-test2.txt (roygbv) - Expected: 11"
result2=$(./part1 part1-test2.txt)
echo "Result: $result2"
if [ "$result2" != "11" ]; then
    echo "FAIL: Expected 11, got $result2"
    exit 1
fi
echo "PASS"

echo ""
echo "Test 3: part1-test3.txt (vbgyor) - Expected: 30"
result3=$(./part1 part1-test3.txt)
echo "Result: $result3"
if [ "$result3" != "30" ]; then
    echo "FAIL: Expected 30, got $result3"
    exit 1
fi
echo "PASS"

echo ""
echo "Test 4: part1-test4.txt (vvvvvv) - Expected: 35"
result4=$(./part1 part1-test4.txt)
echo "Result: $result4"
if [ "$result4" != "35" ]; then
    echo "FAIL: Expected 35, got $result4"
    exit 1
fi
echo "PASS"

echo ""
echo "All tests passed!"