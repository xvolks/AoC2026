# AI assisted solutions

In this directory I'll use AI assistants to compute the solutions of the puzzle.
I'll write the small note for each day, explaining what worked, what didn't.

I plan to use different AI models and computers (limited to my own).
I'll try to use the smallest model, with relatively slow computer until it's not able to do it.
No MCP, no network access to avoid copying published solutions.

## Day 01 - Bash

### Hardware
- Mac M1 Pro
- 16GB RAM
- 10 CPU + 16 GPU

### Software
- oMLX 0.8.5
- Model: LFM3-1.7B-MLX-8bit
- Harness: opencode v2.5.1

### Part1

#### Prompt
Solve the following problem using the bash language. The puzzle input is in file `./puzzle.txt`.
```
--- Day 1: Dusty Shed ---
<snip the day 01 text />
Analyze your list of IDs. What do you get if you multiply together the three IDs which appear most often?
```

#### Timing
Start: 16:57
End:   17:04
Build · LFM3-1.7B-MLX-8bit · 6m 37s · 27.6 tok/s

#### Notes
It did not write anything to the disk, it just answered in the conversation.

I ask it to write a script: `Write a bash script to perform the calculus taking the input file as a parameter`
Build · LFM3-1.7B-MLX-8bit · 2m 11s · 63.9 tok/s
The result is plain wrong.
```
Top 3 most common IDs:
272,7
533,6
271,6
---
Total lines:       2021
Sum:           1092977
Min:           101
Max:           999
```

I ask to fix it: `This is plain wrong, fix it, the output should be a number that is the product of the 3 most common numbers in the input`
Build · LFM3-1.7B-MLX-8bit · 21m 2s · 40.1 tok/s

I still does not work.

This model is unable to produce a working script. Switching to Qwen3.8-9B-mlx-4Bit
`previous model failed to produce a working script. Please write one.`
I had to cleanup all applications from memory, increase the memory with:
```
sudo sysctl iogpu.wired_limit_mb=14336
```

### Part2
