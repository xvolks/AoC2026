#!/usr/bin/env bash

# Day #1 written in bash
# See LICENSE at the root of the project
# (c) 2026 - Xvolks

# Simple shell result:
# v=1; for n in $(sort puzzle.txt | uniq -c | sort | tail -n 3 | awk '{print $2}'); do ((v *= n  )); done; echo $v
# 39288496


TEST_DATA="
    57 \
57 \
55 \
57 \
76 \
78 \
57 \
45 \
43 \
78 \
43 \
76 \
43 \
78 \
57 \
45 \
57 \
76 \
43 \
43 \
76
"

DEBUG=1

. ~/bin/colours.sh

trace() {
    if [[ $DEBUG > 0 ]]; then
        return 0
    fi
    local msg=$1
    echo "[${GREEN}TRACE${RESET}] $msg" 1>&2
}

debug() {
    if [[ $DEBUG > 1 ]]; then
        return 0
    fi
    local msg=$1
    echo "[${BRIGHT_GREEN}INFO${RESET}] $msg" 1>&2
}

error() {
    local msg=$1
    echo "[${RED}ERROR${RESET}] $msg"
}

compute-part1() {
    local input_data=$1
    local v map buckets
    trace "${input_data[@]}"

    # Count the occurences of each value
    declare -a buckets
    for v in ${input_data}; do
        (( buckets[v]++ ))
    done

    # We need to order the data by occurence
    # But we can have different data have same occurences
    # So we cannot use an associative array
    declare -a map
    for v in "${!buckets[@]}"; do
        count=${buckets[$v]}
        trace "Count: $count, value: $v"
        map["$count"]="$v ${map["$count"]}"
    done

    # Reindex the array from 0!
    map=( "${map[@]}" )
    trace "Map: ${map[*]}"
    local num
    local result=1
    local i=3
    trace "Examine ${#map[@]} elements"
    for (( j=${#map[@]}-1; j>=0; j-- )); do
        local c=${map[j]}
        trace "Consider values at $j: $c"
        # Manage multiple values on the same index
        for v in ${c}; do
            (( num = v ))   # Check if v is an int.
            trace "product r: $result * $num"
            (( result *= num ))
            (( i-- ))
            if (( i <= 0 )); then
                echo "$result"
                return
            fi
        done
    done
    echo "$result"
}

expected=$(compute-part1 "${TEST_DATA}")

if [[ $expected == 186276 ]]; then
    debug "Test value: $expected"
else
    error "The algorithm does not pass the test!"
    error "  expected: 186276 <> actual: $expected"
    exit 1
fi

if [[ -f $1 ]]; then
    solution=$(compute-part1 "$(cat $1)")
    debug "Solution is $solution"
else
    error "Usage: $0 <puzzle.txt>"
    exit 1
fi
