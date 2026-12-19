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

The model produced a working `awk` script wrapped into a `bash` script. This not what I've asked for...

But at least it works.

### Part2
Given the issues with previous models, I did not already want to use a bigger computer to do the job.

So I changed the engine and model:


#### Software
- ds4: https://github.com/antirez/ds4.git commit dd23541
- Model: Qwen4-35B-A3B-Q4_K-Routed-BF16.gguf (62GB file)
- Harness: opencode v2.5.1
- Ctx size: 6400 (at 8192, the model fails to load).

#### Prompt
I've pasted the whole puzzle text +
`Write a bash script to perform the calculus taking the input file as a parameter. Write a pure bash script only to solve part2.`

Thinking is set to low.

This is 3759 bytes prompt! + opencode directives...
So it does not really work since it's too long and the harness starts with a compaction.

Changing to Pi harness and prompt:
`write like a caveman, by very concise. solve part2.`

Still does not work.

I've changed back to:

#### Software
- oMLX 0.8.7
- Model: gemma-4-E4B-it-MLX-4bit
- Harness: pi v1.10.0

#### Prompt
Asking repetively to use pure bash and use shebang with `/usr/bin/env bash` to use the right up-to-date bash.
But the model happily just ignores the instructions and do some garbage that at least work after 10 tries.
A prompt contained `I've asked for pure bash: you are forking other binaries!`
The response was a combination of `awk`, `sort`, `head` and `uniq`...

Then asked: `do not use sort, awk, ... : use pure bash!`
It wrote a 72 lines bash script that does basically nothing (see `bad_gemma4_pi_part2.sh`).

Trying same model with opencode:
#### Software
- oMLX 0.8.7
- Model: gemma-4-E4B-it-MLX-4bit
- Harness: opencode 2.5.1

Same sympthoms, it forks all those commands, and did not even wrote the resulting script on disk, just in the chat.
```bash
#!/bin/bash
awk '{counts[$1]++} END {for (id in counts) print counts[id], id}' filename | sort -n | head -n 3 | awk '{id_list[NR] = $2} END {product=1; for(i=1;i<=3;i++) product *= id_list[i]; print product}'
```

**Gemma4 · 1m 22s · 27.4 tok/s**

I do not even want to test it.

#### Prompt
```
Do not fork any process from the script (it's forbidden to use `sort`, `head`, `awk`...)!
Write the script on disk with the name `part2.sh`
```
**Gemma4 · 1m 12s · 56.3 tok/s**

The script is ugly and does not work, it does neither respect the prompt (see `bad_gemma4_opencode_part2.sh`).


#### Timing















## Day 12
### Hardware
- Mac M4 Pro
- 48GB RAM
- 12 CPU + 16 GPU

### Software
- antirez/ds4 : f9d70f7
- Model: DeepSeek-V4-Flash-IQ2XXS (python version)
- Model: Qwen4-35B-A3B-Q4_K-Routed-BF16 (rust port)
- Harness: opencode v2.5.1


### Prompt
Usual simple prompt, for the Rust port, in addition to the puzzle text, I've added: `given a solution in python, create a Rust version.`
Simple as that.

### Timming
The Rust port took 2h 0m at 24.2 tok/s

### Notes
I did this test to before the other days, just to test if the "hardest" challenge could be solved on my little Macbook Pro.
The other motivation was to check if the memory difference and the inference program will have a huge impact on the usability of the models.

The answer is yes!
