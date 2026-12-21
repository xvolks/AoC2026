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

declare -a arr
i=0
while (( i < n_ids )); do
    arr[$i]="${ids[$i]} ${freq[${ids[$i]}]}"
    ((i++))
done

# Print all entries with their original index
echo "All entries (orig_idx id count):"
for i in "${!ids[@]}"; do
    id="${ids[$i]}"
    f="${freq[$id]}"
    printf "  %d %d %d\n" "$i" "$id" "$f"
done
