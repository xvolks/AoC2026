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

echo "All arr entries:"
for ((i=0; i<n_ids; i++)); do
    echo "  [$i] ${arr[$i]}"
done
