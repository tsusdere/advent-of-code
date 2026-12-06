# Advent of Code 2026

Rust solutions for [Advent of Code 2026](https://adventofcode.com/2026). Each
day is a separate Cargo binary. The starter uses Rust edition 2024 (Rust 1.85+)
and has no external dependencies.

## Run a day

Run the commands below from this `2026/` directory.

Save your personal puzzle input from the Advent of Code site as
`inputs/dayNN.txt`, where `NN` is the two-digit day number. Files under `inputs/`
are ignored by Git.

```sh
cargo run --bin day01
cargo test --bin day01
```

In [`src/bin/day01.rs`](src/bin/day01.rs), implement `part1` and `part2`.
Each part prints `not implemented` until it returns an answer. Paste the puzzle
example into `SAMPLE`, replace the placeholder expected answers, and remove each
test's `#[ignore]` when its example and expected answer are ready.

## Start the next day

Day 2 has a starter in [`src/bin/day02.rs`](src/bin/day02.rs). Save your input
as `inputs/day02.txt`, then run:

```sh
cargo run --bin day02
cargo test --bin day02
```

For later days, copy the starter and update the input path to match the new
day number.
