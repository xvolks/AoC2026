#!/bin/bash

declare -A freq

while IFS= read -r line; do
    read -ra parts <<< "$line"
    for part in "${parts[@]}"; do
        id="${part##* }"
        id="${id% }"
        id="${id#$ }"
        if [[ "$id" =~ ^[0-9]+$ ]]; then
            ((freq["$id"]++))
        fi
    done
done < "$1"

echo "All pairs (count id):"
for id in "${!freq[@]}"; do
    echo "  ${freq[$id]} $id"
done
