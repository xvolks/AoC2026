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

echo "After building arr:"
echo "  arr[0] = ${arr[0]}"
echo "  arr[1] = ${arr[1]}"
echo "  arr[2] = ${arr[2]}"
echo "  arr[3] = ${arr[3]}"
echo "  arr[4] = ${arr[4]}"
echo "  arr[5] = ${arr[5]}"
echo "  arr[6] = ${arr[6]}"
echo "  arr[7] = ${arr[7]}"

prod=1
p=0

for ((k=0; k<3; k++)); do
    best_i=-1
    best_count=-1
    best_id=-1

    for ((i=p; i<n_ids; i++)); do
        read -r id cnt <<< "${arr[$i]}"
        if (( cnt < best_count )) || (( cnt == best_count && id < best_id )); then
            best_count=$cnt
            best_id=$id
            best_i=$i
        fi
    done

    if (( best_i != -1 )); then
        temp="${arr[$p]}"
        arr[$p]="${arr[$best_i]}"
        arr[$best_i]="$temp"
    fi

    read -r id cnt <<< "${arr[$p]}"
    prod=$((prod * id))

    echo "  After pass $k (p=$p): arr[$p] = ${arr[$p]}, arr[best_i=$best_i] = ${arr[$best_i]}, product=$prod"
    ((p++))
done

echo "Final product: $prod"
