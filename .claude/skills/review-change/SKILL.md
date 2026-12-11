---
name: review-change
description: Review the current uncommitted changes (or a given commit range) against this project's conventions in CLAUDE.md - test-driven development, separation of game logic from GPUI, Rust style - and any active OpenSpec change. Use when the user asks to review their changes, check work before committing, or says "review".
---

# Review a change

Review the changes and report findings. Don't edit any files unless the user
asks you to fix something.

## 1. Find out what changed

- With no argument: review uncommitted changes (`git diff HEAD` plus untracked
  files from `git status`).
- With an argument (a commit, range or branch): review `git diff <arg>`.
- Read each changed file in full where context matters, not just the diff hunks.
- If `openspec/changes/` has an active change (not under `archive/`), read its
  proposal, specs and tasks.

## 2. Run the checks

Run all three and note every failure:

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## 3. Review against the project rules

**Correctness**
- Sudoku rules applied correctly: rows, columns and boxes; givens can't be
  edited; the win condition is right.
- Works for any box shape `box_rows × box_cols`, including non-square ones
  like 2×3. No hard-coded `9`, `3` or `81`. Rows and columns aren't mixed up
  (2×3 and 3×2 are different layouts).
- Each box dimension is between 2 and 6.
- Digit symbols follow the rule in CLAUDE.md: `1`–`n` when `n ≤ 9`; otherwise
  starting at `0`, then `1`–`9`, then `A`, `B`, … (hexadecimal for 4×4 boxes).
- Edge cases: empty cells, out-of-range values, a board with no solution or
  more than one.

**Tests (TDD)**
- Every new or changed behavior has a test. Every bug fix has a test that
  reproduces the bug.
- Tests check behavior through the public API and are named after it.
- Randomness uses a seeded RNG in tests, so results are deterministic.
- Board logic is tested with at least one non-square box shape (e.g. 2×3).
- Missing tests count as a finding, not a nit.

**Architecture**
- Game-logic modules don't import `gpui`.
- Views contain no game rules. They only render state and forward input.

**Rust style**
- No `unwrap`/`expect`/`panic!` outside tests unless a comment explains why it
  can't fail. Errors are `Result` with project error enums.
- Newtypes instead of raw `u8`/`usize` for digits and positions.
- No `unsafe`. No `#[allow]` without a reason comment.
- Public items have doc comments.
- New dependencies were asked for.

**OpenSpec** (only if there's an active change)
- The code matches the change's specs. Finished tasks are checked off, and no
  checked-off task is left undone.

## 4. Report

Start with the check results: pass or fail for each command.

Then list findings, most severe first, each with `file:line`, what's wrong and
a suggested fix. Group them as:

1. **Must fix:** bugs, failing checks, missing tests, broken project rules.
2. **Should fix:** style and clarity problems.
3. **Nits:** optional.

If there are no findings, say so plainly. Don't pad the report.
