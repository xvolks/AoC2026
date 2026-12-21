#!/bin/bash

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

declare -A freq
for ((i=0; i<n_ids; i++)); do
    key="${ids[$i]}"
    freq["$key"]=$(( ${freq[$key]:-0} + 1 ))
done

declare -a arr
i=0
while (( i < n_ids )); do
    arr[$i]="${ids[$i]} ${freq[${ids[$i]}]}"
    ((i++))
done

# Initialize with first 3 entries
best1_count=-1
best1_id=-1
best2_count=-1
best2_id=-1
best3_count=-1
best3_id=-1

for ((i=0; i<3 && i<n_ids; i++)); do
    read -r id cnt <<< "${arr[$i]}"
    if (( best1_count < 0 )) || (( cnt < best1_count )) || (( cnt == best1_count && id < best1_id )); then
        best2_count=$best1_count
        best2_id=$best1_id
        best3_count=$best2_count
        best3_id=$best2_id
        best1_count=$cnt
        best1_id=$id
    elif (( best2_count < 0 )) || (( cnt < best2_count )) || (( cnt == best2_count && id < best2_id )); then
        best3_count=$best2_count
        best3_id=$best2_id
        best2_count=$cnt
        best2_id=$id
    elif (( best3_count < 0 )) || (( cnt < best3_count )) || (( cnt == best3_count && id < best3_id )); then
        best3_count=$cnt
        best3_id=$id
    fi
    echo "  After i=$i: best1: ($best1_count,$best1_id), best2: ($best2_count,$best2_id), best3: ($best3_count,$best3_id)"
done

prod=$best1_id
prod=$((prod * best2_id))
prod=$((prod * best3_id))

echo "Result: $prod"
