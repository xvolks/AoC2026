# Day12

## Liminary thoughts
According to https://adventofcode.com/2026/day/12
after all eight recursive expansions you would be left with a 9765625x9765625 map
so it's a grid of 95367431640625 cells, even with 1 bit per cell its grid of
10 TB of data!

So there have optimizations to do.

## Optimization on mundane mode
Looking at the final maze parts from example:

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

## Expanding in recursive mode
Performing the *recursive expansion* seems to be an other piece of code that could explode very fast even if we
expand on references to earlier vectors `[V(i)]`

```
Rooms
 "T"      "t"     "9"     "2"                                                                           
92tt9    t9tt9   92229   92299                                                                            
2929t    9t2tt   ttt9t   222t2                                                                            
TTt2T    t9t9t   t2ttt   222t2                                                                            
ttt29    tt22t   t9t29   9t222                                                                            
99t9t    9tt29   9tt9t   29229                                                                            

1st line T expanded once
  9     2     t     t     9
92229 92299 t9tt9 t9tt9 92229                                                 
ttt9t 222t2 9t2tt 9t2tt ttt9t                                                 
t2ttt 222t2 t9t9t t9t9t t2ttt                                                 
t9t29 9t222 tt22t tt22t t9t29                                                 
9tt9t 29229 9tt29 9tt29 9tt9t                                                 

1st line of expanded T once, expanded once (so 2 times)
                9                              2
    9     2     2     2     9      9     2     2     9     9    ...
  ⑨2229 92299 92299 92299 92229  92229 92299 92299 92229 92229 
  ⓣtt9t 222t2 222t2 222t2 ttt9t  ttt9t 222t2 222t2 ttt9t ttt9t 
9 ⓣ2ttt 222t2 222t2 222t2 t2ttt  t2ttt 222t2 222t2 t2ttt t2ttt 
  ⓣ9t29 9t222 9t222 9t222 t9t29  t9t29 9t222 9t222 t9t29 t9t29 
  ⑨tt9t 29229 29229 29229 9tt9t  9tt9t 29229 29229 9tt9t 9tt9t
...

1st col of expanded T once, expanded once more (so 3 times)
                9                              2
    9     2     2     2     9      9     2     2     9     9    ...
  92229 92299 92299 92299 92229                                   
  ttt9t 222t2 222t2 222t2 ttt9t                                   
⑨t2ttt 222t2 222t2 222t2 t2ttt    ------------------------------->                               
  t9t29 9t222 9t222 9t222 t9t29                                   
  9tt9t 29229 29229 29229 9tt9t                                   
  
  t9tt9                                                                        
  9t2tt                                                                        
ⓣt9t9t        ------------------------------->                                                                
  tt22t                                                                        
  9tt29
  
  t9tt9                                                                        
  9t2tt                                                                        
ⓣt9t9t        ------------------------------->                                                                   
  tt22t                                                                        
  9tt29

  92229 92299 92299 92299 92229                                   
  ttt9t 222t2 222t2 222t2 ttt9t                                   
⑨t2ttt 222t2 222t2 222t2 t2ttt    ------------------------------->                               
  t9t29 9t222 9t222 9t222 t9t29                                   
  9tt9t 29229 29229 29229 9tt9t                                   

```

We can see that's impossible to represent after very few iterations.
After 8, it's so gigantic, that there's no way it woud fit into memory
for a 5×5 grid, each cell is:
  - round #0: 5×5 (the puzzle input)
  - round #1: 25×25 
  - round #2: 125×125 
  - round #3: 625×625 
  - round #4: 3125×3125 
  - round #5: 15625×15625 
  - round #6: 78125×78125 
  - round #7: 390625×390625 
  - round #8: 1953125×1953125 
  - round #9: 9765625×9765625 (mundane mode)

Even the test is not fitting the memory (as we saw earlier ≈ 10TB of data)

The real data is a basic grid of 19×19 -> (19¹⁰)² cells: 
```
(6131066257801×6131066257801)²=37589973457545958193355601 bits

This is 3,979 ZetaBytes, so at least 10 times the estimated size of the whole planetary internet.
(Source: question `what is the estimate storage of whole internet?` asked to Google AI mode.
 Answer: The total volume of digital data created, captured, and stored worldwide is estimated at roughly 150 to 200+ zettabytes in recent years. [...] IDC projecting it to top 394 zettabytes by 2028. [...])
```

So with the compression described in paragraph `Optimization on mundane mode`, we should be able to solve at round 8:
  - This is still way too large, but let's think about it, at round #8 we have a side of 19⁹ cells, with 19⁸ entries
  - so we have 19⁸ starts and 19⁸ exits of the gigantic maze, so 19¹⁶, so ≈2.88e20.
  - after some research, the idea is to do a single pass with: 
    - all entries connected from one virtual point
    - all exits connected from one other virtual point
  - we cannot deploy the 8 whole recursive expansions, the algoritm should perhaps calculate at each step the final 
    geometry of the maze, basically having a function giving for any point `i` all four neighbours? I fear, that just 
    the visited Dictionnary will overflow memory.
  - I'll try to implement something, just to see where it goes...
    



  




[back](../../../README.md)
