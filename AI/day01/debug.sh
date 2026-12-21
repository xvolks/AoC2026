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
    ((freq[ids[i]]++))
done

echo "Frequencies:"
for id in "${!freq[@]}"; do
    echo "  ID=$id count=${freq[$id]}"
done
