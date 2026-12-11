# sudoku-gpui

A desktop Sudoku game written in Rust, using [GPUI](https://www.gpui.rs/) for the user interface.

> **Status:** early development. The game isn't playable yet.

## Requirements

- Rust 1.85 or newer (the crate uses the 2024 edition)
- Linux: works under both Wayland and X11. GPUI needs some system development
  libraries to build; if the build fails, the error message names the missing ones.

## Getting started

```sh
cargo run      # build and launch the game
cargo test     # run the test suite
```

## Development

The project is developed test-first (red, green, refactor). Before a change
is considered done, all of these must pass:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

The game logic (board, rules, solver, generator) is kept separate from the GPUI
layer, so it can be unit-tested without a UI.

Features are planned with [OpenSpec](https://github.com/Fission-AI/OpenSpec):
specs live in `openspec/specs/`, and proposed changes in `openspec/changes/`.

Coding conventions are listed in [`CLAUDE.md`](CLAUDE.md).
