# Proposal

## Why

The project has no game logic yet: `src/main.rs` is an empty stub. Every later
feature (UI, solver, puzzle generator) needs a board model to build on. That
model has to support every box shape from 2×2 to 6×6, including non-square
ones like 2×3, from the start. Retrofitting variable sizes onto a fixed 9×9
model later would touch everything.

## What Changes

- Add a board shape defined by `box_rows × box_cols`, each between 2 and 6,
  giving a side length `n = box_rows * box_cols` (4 to 36).
- Add validated positions (row, column) and digits (`1..=n`) for a given shape.
- Add a board whose cells are empty, hold a given (fixed puzzle digit), or
  hold a digit the player entered.
- Create a board from a shape and a set of givens. Givens that break the
  Sudoku rules are rejected.
- Let the player enter and clear digits in non-given cells. Entering a digit
  that conflicts with another cell is allowed; the board reports the conflict.
- Report which cells are in conflict (same digit twice in a row, column or
  box) and whether the board is solved (every cell filled, no conflicts).
- Convert digits to their on-screen symbols and back: `1`–`n` when `n ≤ 9`,
  otherwise `0`–`9` then `A`–`Z`.
- All of this is plain Rust with no `gpui` dependency, set up as a library
  crate that the binary can use.

Out of scope, for later changes: solver, puzzle generator, checking that a
puzzle has exactly one solution, pencil marks, undo, saving and loading, and
any UI.

## Capabilities

### New Capabilities
- `board-model`: board shapes and their limits, positions, digits, cells
  (empty, given, entered), creating a puzzle from givens, entering and clearing
  digits, conflict detection and the solved check.
- `digit-symbols`: how digits are shown as characters for each board size, and
  parsing characters back into digits.

### Modified Capabilities

None. There are no existing specs.

## Impact

- New library crate root `src/lib.rs` with new modules for the board model and
  digit symbols. `src/main.rs` is unchanged by this change.
- No new dependencies.
- Gives later changes (UI, solver, generator) a public API to build on.
