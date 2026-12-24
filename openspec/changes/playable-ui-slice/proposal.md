# Proposal

## Why

The board model is done, but there's nothing to play: `src/main.rs` still
prints "Hello, world!". GPUI is the least-known part of the stack, so a thin
playable slice now shows how drawing a variable-size grid, focus and keyboard
input work before the solver and generator are built on top.

## What Changes

- Add a public puzzle text format to the logic layer: one line per row, one
  symbol per cell, `.` for an empty cell. The board shape is passed in
  separately. Parsing it replaces the `#[cfg(test)]` `board_from_rows` helper.
- Ship a few hand-written puzzles in the logic layer: one each for 2×3, 3×3
  and 4×4 boxes (6×6, 9×9 and 16×16 boards). Each comes with its solution so
  tests can check that the puzzle is consistent.
- Add a game session to the logic layer: a board plus the selected cell.
  Moving the selection with arrow keys stops at the edges. Typed characters
  are entered through the digit-symbol parser. Backspace and delete clear the
  cell, and the session ignores input that doesn't apply (a non-symbol, or a
  given cell).
- Replace the stub `main` with a GPUI window that:
  - shows the grid for any shape, with thicker lines between boxes;
  - styles givens and entered digits differently and tints conflicting cells;
  - shows a "Solved!" banner when the board is solved;
  - lets the player select a cell by clicking it or with the arrow keys, type
    a symbol to enter it, and press backspace or delete to clear it;
  - has a picker with one button per built-in puzzle. Choosing one starts it
    from scratch and discards the current progress.

Out of scope, for later changes (see `docs/roadmap.md`): solver, puzzle
generator, checking that a puzzle has a unique solution, pencil marks, undo,
saving and loading, 5×5 and 6×6 boxes in the UI, and scaling the grid to the
window size.

## Capabilities

### New Capabilities
- `puzzle-format`: the text format for a puzzle's givens and the errors for
  malformed text.
- `builtin-puzzles`: the hand-written puzzles the game ships with, one per
  supported starter shape, each with a consistent solution.
- `game-session`: a puzzle being played: the selected cell, moving the
  selection, and turning typed characters and clear requests into board
  changes.
- `board-view`: what the game window shows and how mouse and keyboard input
  reach the game session.

### Modified Capabilities

None. `board-model` and `digit-symbols` are used as they are.

## Impact

- New library modules for the puzzle format, the built-in puzzles and the
  game session, all free of `gpui`.
- `src/main.rs` and new binary-only UI modules use `gpui` and
  `gpui_platform`, which are already dependencies.
- Testing the UI wiring needs gpui's `test-support` feature as a
  dev-dependency (approved, see design).
- The `board_from_rows` test helper is replaced by the public parser.
