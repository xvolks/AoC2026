#!/usr/bin/env bash

# calc.sh - Output the product of the three most frequent numbers in a file.
#
# Usage: ./calc.sh <input_file>
set -x
if [ $# -ne 1 ]; then
    echo "Usage: $0 <input_file>"
    exit 1
fi

file="$1"

# Use awk to accumulate the product in the main shell context (via pipeline).
# awk runs in the main context when attached via a pipeline (not a subshell).
# 'x' is awk's variable name and accumulates the product.
awk 'BEGIN { top3[0]=0; top3[1]=0; top3[2]=0 }
{freq[$1]++} END {
    n = 0
    for (num in freq) {
        # Check against top3[0] (highest freq)
        if (freq[num] > freq[top3[0]]) {
            # Shift top3 down
            if (top3[0] != "") { top3[2] = top3[1]; top3[1] = top3[0] }
            if (top3[1] != "") { top3[1] = top3[0] }
            top3[0] = num
        } else if (freq[num] > freq[top3[1]]) {
            # Shift top3 down
            if (top3[1] != "") { top3[2] = top3[1] }
            top3[1] = num
        } else if (freq[num] > freq[top3[2]]) {
            top3[2] = num
        }
        n++
    }
    x = 1
    for (i = 0; i < 3; i++) {
        x = x * top3[i]
    }
    printf "%.0f\n", x
}' "$file" | sed 's/\..*//'
