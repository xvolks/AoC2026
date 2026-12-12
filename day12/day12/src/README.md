# Day12
According to https://adventofcode.com/2026/day/12
after all eight recursive expansions you would be left with a 9765625x9765625 map
so it's a grid of 95367431640625 cells, even with 1 bit per cell its grid of
10 TB of data!

So there have optimizations to do.
looking at the final maze parts from example:

Room T:
```
  passing here --+
                 V
               ##.##
               ##..#
passing here ->..#..<-- passing here
               #...#
               ##.##
                 ^
                 |
   passing here -+
```
- Room `t` connects top <--> right and left <--> bottom.
- Room `9` connects nothing it's basically a wall.
- Room `2` connects top <--> left and right <--> bottom

So each room can be considered as semi passing block (depending where you're comming
from and going to) with cost of traversal:

If we order the possible traversals like this (pseudo-clockwise):
- top <--> right
- right <--> bottom
- bottom <--> left
- left <--> top
- top <--> bottom
- left <--> right

And assign a cost of tranversal to each way:
- 0 for blocked (since it's not possible to really go through with zero step),
- n for the number of step for a possible traversal (number of dots to pass).

We can describe each room like this:
- Room `T`:
```
[
 5,
 5,
 5,
 9,
 7,
 7,
]
```

So we compressed that room to 6 bytes. That is not much since it should take only
25 bits, if represented as bools...

Looking at the real input, the basic maps are 19x19, so 361 bits ≈ 46 bytes, so it's worth it!

The passageway is still centered on each map, good!

So for now, my idea is to solve each basic puzzle for the 6 possible ways and
populate a vector of data `V(i)` giving us a list `[V(T), V(t), ...]` of known passageways through each "tile".

Performing the *recursive expansion* seems to be an other piece of code that could explode very fast even if we
expand on references to earlier vectors `[V(i)]`

[back](../../../README.md)
