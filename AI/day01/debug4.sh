#!/bin/bash

# Phase 1: Read all IDs into indexed array
declare -a ids
declare -i cid=0

while IFS= read -r line; do
    read -ra parts <<< "$line"
    for part in "${parts[@]}"; do
        id="${part##* }"
        id="${id% }"
        id="${id#$ }"
        if [[ "$id" =~ ^[0-9]+$ ]]; then
            ids[$cid]=$id
            ((cid++))
        fi
    done
done < "$1"

n_ids=$cid

# Phase 2: Count frequencies
declare -A freq
for ((i=0; i<n_ids; i++)); do
    freq[ids[i]]=$((freq[${ids[$i]}] + 1))
done

# Phase 3: Build arr
declare -a arr
i=0
while (( i < n_ids )); do
    arr[$i]="${ids[$i]} ${freq[${ids[$i]}]}"
    ((i++))
done

echo "n_ids = $n_ids"
echo "First 5 arr entries:"
for ((i=0; i<5 && i<n_ids; i++)); do
    read -r id cnt <<< "${arr[$i]}"
    echo "  [$i] id=$id count=$cnt"
done
echo "..."
echo "Last 5 arr entries:"
tail=$((n_ids - 5))
for ((i=tail; i<n_ids; i++)); do
    read -r id cnt <<< "${arr[$i]}"
    echo "  [$i] id=$id count=$cnt"
done
