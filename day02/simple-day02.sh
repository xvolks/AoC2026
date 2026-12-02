#!/usr/bin/env bash

# This is a simplified part2 version
# it works because for we can see the puzzle.txt as sorted by letter
# cat puzzle.txt | sed -e 's/./&\n/g' | grep -v '^$' | sort | uniq -c
# 241 b
# 218 g
# 174 o
# 117 r
# 174 v
# Notice: here there are no yellow waypoints.
# Starting with red we have 117 reds needing 6 moves each.
# except the last one needing 5 moves to go to the next waypoint
# which is violet, now we have 174 violets, but only 173 generates 6 moves,
# next one needs 5 moves to go to blue, 240 and so on.
# Moving from green to orange needs only 4 moves since yellow is missing.
# The last one is orange that stops, so all of them are 6 moves.
#
# echo '(116*6) + 5 + (173*6) + 5 + (240*6) + 5 + (217*6) + 4 + (174*6)' | bc
# 5539
# This can be factorized by 6:
# echo '(((117-1)+(174-1)+(240-1)+(217-1)+174)*6) + 3*5 + 4' | bc
# echo '((all_characters-4) * 6) + 19' | bc
# echo '(all_characters * 6) -24 + 19' | bc
# echo '(all_characters * 6) - 5' | bc
# -1 to remove the newline
# with all_characters=$(($(cat puzzle.txt | wc -c) -1))


# -1 to remove the \n form the count.
letters=$(( $(cat puzzle.txt | wc -c ) - 1 ))
echo $(( letters * 6 - 5 ))
