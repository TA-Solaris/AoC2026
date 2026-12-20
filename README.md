# Advent of Code 2026

A repository for my Advent of Code 2026 solutions in Rust.

<!--- advent_readme_stars table --->
## 2026 Results

| Day | Solution | Part 1 | Part 2 |
| :---: | :---: | :---: | :---: |
| [Day 1](https://adventofcode.com/2026/day/1) | [main.rs](src/bin/d1/main.rs) | ⭐ | ⭐ |
| [Day 2](https://adventofcode.com/2026/day/2) | [main.rs](src/bin/d2/main.rs) | ⭐ | ⭐ |
| [Day 3](https://adventofcode.com/2026/day/3) | [main.rs](src/bin/d3/main.rs) | ⭐ |   |
<!--- advent_readme_stars table --->

## Project Structure

```text
.
├── flake.nix / flake.lock     # Pinned Nix dev shell
├── Cargo.toml / Cargo.lock   # Rust package
├── d_template.rs            # Copy when new day starts
└── src/bin/d1/
    ├── main.rs              # parse → part1 / part2; CLI
    ├── example1.txt         # Part 1 example
    ├── example2.txt         # Part 2 example
    └── input.txt            # Add locally; git ignores
```

## Running the Code

Run from repo root. `nix develop`.

```sh
nix develop
cargo fmt
cargo clippy
```

```sh
cargo run --bin d1 -- 1 src/bin/d1/example1.txt
cargo run --release --bin d1 -- 2 src/bin/d1/input.txt
```
