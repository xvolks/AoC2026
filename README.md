# AoC2026
Advent Of Code 2026

An attempt to solve this year AoC in a different language everyday.

## Day 01 - bash
The problems were solved in shell then bash.
The difference between part #1 and #2 is minimal.

The main difficulty in bash (and probably any language using Map/Dictionary to store the count), is that the intesting values have doubles and pushing a second value on the same key, overwrites the previous value.

## Day 02 - C
The problems were solved in C.
The differences between part #1 and #2 are :
- Even if the journey begins at a `red` waypoint, we do not have to add a `red` waypoint as first step, since the sorting always begin by `red`
 - Caution: can a full puzzle input have no `red` in its waypoints, in this case it might need a that initial step (not implemented here).
- The possible waypoints must be iterated in reverse order in part2 (see: part2.c:7 waypoints_r[] declaration)
