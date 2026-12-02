# Advent of Code 2026

Rust solutions for [Advent of Code 2026](https://adventofcode.com/2026). Each
day is a separate Cargo binary. The starter uses Rust edition 2024 (Rust 1.85+)
and has no external dependencies.

## Run a day

Run the commands below from this `2026/` directory.

Save your personal puzzle input from the Advent of Code site as
`inputs/day01.txt`. Files under `inputs/` are ignored by Git.

```sh
cargo run --bin day01 < inputs/day01.txt
cargo test --bin day01
```

In [`src/bin/day01.rs`](src/bin/day01.rs), implement `part1` and `part2`.
Each part prints `not implemented` until it returns an answer. Paste the puzzle
example into `SAMPLE`, replace the placeholder expected answers, and remove each
test's `#[ignore]` when its example and expected answer are ready.

## Start the next day

Copy a day's source file, reset its solutions and sample tests, and use the new
day number in the commands:

```sh
cp src/bin/day01.rs src/bin/day02.rs
cargo run --bin day02 < inputs/day02.txt
cargo test --bin day02
```
