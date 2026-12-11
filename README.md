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

Git hooks are managed by [pre-commit](https://pre-commit.com). Install it
(e.g. `uv tool install pre-commit` or `pipx install pre-commit`), then enable
the hooks once after cloning:

```sh
pre-commit install
```

They run basic file checks and `cargo fmt` before each commit, check that
commit messages follow
[Conventional Commits](https://www.conventionalcommits.org/), and run clippy
and the tests before each push. CI runs the same checks on every pull request.

The game logic (board, rules, solver, generator) is kept separate from the GPUI
layer, so it can be unit-tested without a UI.

Features are planned with [OpenSpec](https://github.com/Fission-AI/OpenSpec):
specs live in `openspec/specs/`, and proposed changes in `openspec/changes/`.

Coding and git conventions are listed in [`CLAUDE.md`](CLAUDE.md).

## Releases

Work happens on branches named `<type>/<description>` (e.g.
`feat/core-board-model`). Pull requests are squash-merged, and their titles
must follow Conventional Commits.

After each merge to `main`,
[release-please](https://github.com/googleapis/release-please) opens or
updates a release pull request that bumps the version in `Cargo.toml` and
updates `CHANGELOG.md`. While the version is `0.x`, `fix` bumps the patch
version and `feat` or a breaking change bumps the minor version. Merging the
release pull request tags the version and publishes a GitHub release.
