# Advent of Code

My solutions to [Advent of Code](https://adventofcode.com), organised by year.

```
<year>/Day-<n>/
  input.txt       puzzle input
  puzzle-1.cpp    part one
  puzzle-2.cpp    part two
```

## Running

```sh
cd 2025/Day-1
g++ -O2 -o puzzle-1 puzzle-1.cpp && ./puzzle-1
```

Most solutions read `input.txt` from the current directory; a few take the input path as an argument (`./puzzle-1 input.txt`).

Mostly C++, with the occasional Python solution (`python puzzle-2.py`).
