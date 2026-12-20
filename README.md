# Advent of Code 2026

A repository for my Advent of Code 2026 solutions in Rust.

<!--- advent_readme_stars table --->

<!--- advent_readme_stars table --->

## Project Structure

```text
.
├── flake.nix / flake.lock     # Pinned Nix dev shell
├── Cargo.toml / Cargo.lock   # Rust package
├── d_template.rs            # Copy when new day starts
└── src/bin/d1/
    ├── main.rs              # parse → part1 / part2; CLI
    ├── example.txt          # Tracked example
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
cargo run --bin d1 -- 1 src/bin/d1/example.txt
cargo run --release --bin d1 -- 2 src/bin/d1/input.txt
```
