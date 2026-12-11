# Sudoku (Rust + GPUI)

A desktop Sudoku game written in Rust, with GPUI for the UI.

## Commands
- Build and run: `cargo run`
- Test: `cargo test`
- Lint: `cargo clippy --all-targets -- -D warnings`
- Format: `cargo fmt` (CI style check: `cargo fmt --check`)

Before calling a change done, run tests, clippy and fmt. All three must pass.

## Board sizes
- Board size is not fixed at 9×9. A board is defined by its box shape,
  `box_rows × box_cols`, and the boxes don't have to be square: 2×3 boxes
  make a 6×6 board, 3×3 make 9×9, 3×4 make 12×12.
- The side length is `n = box_rows * box_cols`. Each row, column and box holds
  the digits `1..=n` exactly once.
- 2×3 and 3×2 are different layouts. Keep track of which dimension is rows and
  which is columns.
- `box_rows` and `box_cols` are each between 2 and 6, so boards range from
  4×4 (2×2 boxes) to 36×36 (6×6 boxes).
- Digits are stored as numbers `1..=n`. How they show on screen depends on `n`:
  - `n ≤ 9`: symbols `1`–`n`.
  - `n > 9`: symbols start at `0`, followed by `1`–`9`, then `A`, `B`, …
    So digit 1 shows as `0`, digit 10 as `9`, digit 11 as `A`. A 4×4-box board
    uses hexadecimal `0`–`F`; a 6×6-box board uses `0`–`9` plus `A`–`Z`.
- Converting a digit to its symbol (and back) is a plain function outside the
  GPUI layer that takes the board size, so it can be tested.
- Don't hard-code `9`, `3` or `81` anywhere. Read sizes from the board's shape.
- Tests cover at least one non-square box shape (e.g. 2×3), not just 3×3.

## Architecture
- Keep the game logic (board, rules, validation, solver, puzzle generator) in its
  own modules that don't use `gpui`. Logic like this is easy to unit-test.
- Keep the GPUI layer thin. It turns the game state into UI elements and turns
  user input into calls on the game logic. Game rules don't belong in views.
- Anything random (such as puzzle generation) takes a seedable RNG as a
  parameter, so tests always get the same result.

## Test-driven development
- Red, green, refactor: write a failing test first, run it and watch it fail,
  write the minimum code to make it pass, then clean up while it stays green.
- A bug fix starts with a test that reproduces the bug.
- Unit tests go in `#[cfg(test)] mod tests` next to the code. Name tests after
  the behavior they check, e.g. `rejects_duplicate_in_row`.
- Test behavior through the public API, not internal details.

## Git
- Never commit directly to `main`. Each piece of work, including each new
  OpenSpec change, gets its own branch from an up-to-date `main`.
- Branch names: `<type>/<short-kebab-description>`, using the commit types
  below. For an OpenSpec change, use the change name, e.g.
  `feat/core-board-model`.
- Commit messages follow Conventional Commits:
  `<type>(<optional scope>): <summary>`.
  - Types: `feat`, `fix`, `refactor`, `test`, `docs`, `style`, `perf`,
    `build`, `ci`, `chore`.
  - Scope is the area touched, e.g. `board`, `symbols`, `ui`, `openspec`.
  - Summary is in the imperative mood, lower case, no trailing period, at most
    72 characters, e.g. `feat(board): detect conflicts in boxes`.
  - Breaking changes get a `!` after the type/scope and a `BREAKING CHANGE:`
    footer.
- Pull requests are squash-merged, so the PR title becomes the commit on
  `main` and must follow the same format. CI checks it.
- Releases are automated by release-please, which works out the next version
  from the commit types. Never edit the version in `Cargo.toml` or
  `CHANGELOG.md` by hand.
- Git hooks are managed by [pre-commit](https://pre-commit.com) in
  `.pre-commit-config.yaml`: file checks and `cargo fmt` on commit, the
  commit message format on commit-msg, clippy and tests on push. Enable them
  once per clone with `pre-commit install`. CI runs the same pre-commit hooks.

## Rust style
- Write idiomatic Rust and keep clippy clean. Don't add `#[allow]` without a
  comment saying why.
- Use types to rule out invalid states, e.g. newtypes like `Digit` and
  `Position` instead of raw `u8`/`usize` values. Their valid range depends on
  the board size, so check it against the board when creating them.
- Code outside tests doesn't use `unwrap`/`expect`/`panic!`, unless a comment
  explains why it can't fail. Return errors as `Result` with your own error enums.
- No `unsafe`.
- Every public item gets a doc comment. Keep functions small and modules focused.
- Ask before adding a dependency.
