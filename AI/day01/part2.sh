#!/bin/bash

# Part 2: Find 3 least common IDs and multiply them (pure bash, no forks)
# Usage: bash part2.sh <input.txt>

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

# Phase 2: Count frequencies using associative array
declare -A freq
for ((i=0; i<n_ids; i++)); do
    key="${ids[$i]}"
    freq["$key"]=$(( ${freq[$key]:-0} + 1 ))
done

# Phase 3: Build indexed list of [id, count] pairs
declare -a arr
i=0
while (( i < n_ids )); do
    arr[$i]="${ids[$i]} ${freq[${ids[$i]}]}"
    ((i++))
done

# Phase 4: Find 3 entries with smallest (count, id)
# Use 3-pass selection: find the k-th smallest by (count, id) for k=0,1,2
# After each pass, the first k entries of `arr` are the k smallest.

prod=1
p=0

for ((k=0; k<3; k++)); do
    # Find the index i in [p, n_ids) whose arr[i] is the smallest (count, id)
    best_i=-1
    best_count=999999999  # Use a large sentinel
    best_id=999999999

    for ((i=p; i<n_ids; i++)); do
        read -r id cnt <<< "${arr[$i]}"
        if (( cnt < best_count )) || (( cnt == best_count && id < best_id )); then
            best_count=$cnt
            best_id=$id
            best_i=$i
        fi
    done

    # Swap arr[p] and arr[best_i]
    if (( best_i != -1 )); then
        temp="${arr[$p]}"
        arr[$p]="${arr[$best_i]}"
        arr[$best_i]="$temp"
    fi

    read -r id cnt <<< "${arr[$p]}"
    prod=$((prod * id))

    ((p++))
done

echo "$prod"
