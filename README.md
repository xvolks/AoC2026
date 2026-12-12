# AoC2026
Advent Of Code 2026

An attempt to solve this year AoC in a different language everyday.

For the most part of the days I used emacs 31.1 with my [configurartion](https://github.com/xvolks/emacs-from-scratch).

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


## Day 03 - Swift
The problems were solved in Swift.
The build/run is done via `build_and_run.sh`, tested on macOS 27.2.1.
I used release build, else the part2 is a bit slow. There is lot of room for improvement.

Release solving time is 2.3 sec.
```
Running .build/out/Products/Release/day03
Part 1: 349
Part 2: 1862

real    0m2.397s
user    0m2.383s
sys     0m0.012s
```

Debug solving time is 34.2 sec 🤯
```
Running .build/out/Products/Debug/day03
Part 1: 349
Part 2: 1862

real    0m34.321s
user    0m34.233s
sys     0m0.078s
```


## Day 04 - Goose
The problems were solved in [Goose](https://github.com/aardappel/goose). This language is recent and very promising.

The part1 was a pain in the arse to master, since my first idea was nearly correct but too complicated and messy to write.

The part2 was very easy, just removing the newlines as stated in the orginal text. I guess that if I were able to make my first idea work it would have been horrible to do.


## Day 05 - Java
The problems were solved in Java. I was using Java21 at the time of writting.

The part1 was pretty obvious and was cooked in few minutes.
I tried to use part1 DFS algoritm for part2, it was just not possible.
I tried after a maxLen of 12 (or 13?), with more than an hour of execution for a wrong answer (~500000 in the sum).

So I switched to BFS algorithm and had the result in 29 ms on my M1 macbook.


## Day 06 - C++
The problems were solved in C++, part2 is still pending until after the 12th.
The issue is to solve the rotation + translation matrix.
Done by hand, but need to write an algorithm in C++ to do it.


## Day 07 - Rust
The problems were solved in C++, part2 is still pending until after the 12th.
There are many overlapping points that are not solved by the naive approach.


## Day 08 - Kotlin
Nothing commited yet part1 is done (easy), part2 is on the way but tricky.


## Day 09 - ????
Not started yet, I was busy on Wednesday.
I will probably look into it in January if I still have time.


## Day 10 - Objective-C
Part1 is relatively easy to do if you just use a library for A* algorithm.
Part2 is tricky, I've read about multi-agent pathfinding (MAPF) problem, I
still need to figure out how to do it.
I plan to use Python next, but after that, I'll miss languages I master.
Looking at the shear difficulty of those problems, no way I will try ASM.
I should have done that in the 2 first days.


## Day 11 - Python
Part1 was very easy, I'm scared for part2...
Part2 is exploding combimations of candidates, my code works only for the sample, for now.


## Day 12 - Rust
I'm starting to miss languages I'm confortable with, and regarding the
difficulty, I'm using Rust again for this one. But it will probably not
be the success or failure trigger on this.
I've started to write my thoughts in dedicated [README.md](day12/day12/src/README.md)
