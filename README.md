# Advent of Code

My solutions to [Advent of Code](https://adventofcode.com), organised by year.

| Year | Language |
| ---- | -------- |
| [2026](2026) | Rust |
| [2025](2025) | C++ (some Python) |

## 2026 — Rust

One Cargo project, one binary per day.

```
2026/
  src/bin/day01.rs    both parts
  inputs/01.txt       puzzle input
```

```sh
cd 2026
cargo run --bin day01
```

## 2025 — C++

```
2025/Day-<n>/
  input.txt       puzzle input
  puzzle-1.cpp    part one
  puzzle-2.cpp    part two
```

```sh
cd 2025/Day-1
g++ -O2 -o puzzle-1 puzzle-1.cpp && ./puzzle-1
```

Most solutions read `input.txt` from the current directory; a few take the input path as an argument (`./puzzle-1 input.txt`). The Python ones run with `python puzzle-2.py`.
