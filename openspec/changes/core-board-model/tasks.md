# Tasks

## 1. Library scaffolding

- [x] 1.1 Add `src/lib.rs` declaring the `board` and `symbols` modules, with empty `src/board.rs`, `src/board/shape.rs`, `src/board/position.rs`, `src/board/digit.rs` and `src/symbols.rs`; verify `cargo build` succeeds and `src/main.rs` is unchanged

## 2. Board shape

- [x] 2.1 Write failing tests for `Shape::new`: 3×3 gives side 9, 2×3 gives side 6, 2×2 and 6×6 give 4 and 36, dimensions 1 and 7 are rejected with `BoxDimensionOutOfRange`; verify they fail
- [x] 2.2 Implement `Shape`, `ShapeError` (with `Display` and `Error`), `side()` and `cell_count()` with doc comments; verify the 2.1 tests pass
- [x] 2.3 Write failing tests for box numbering in a 2×3 shape (cells (0,0)→0, (0,3)→1, (2,0)→2, (5,5)→5) and the 2×3 vs 3×2 orientation scenario; verify they fail
- [x] 2.4 Implement `box_index`; verify the 2.3 tests pass

## 3. Positions and digits

- [x] 3.1 Write failing tests for `shape.position(row, col)`: (5,5) accepted and (6,0) rejected on a 6×6 board; verify they fail
- [x] 3.2 Implement `Position` (carrying its shape) and `ShapeError::PositionOutOfRange`; verify the 3.1 tests pass
- [x] 3.3 Write failing tests for `shape.digit(value)`: 6 accepted, 7 and 0 rejected on a 6×6 board; verify they fail
- [x] 3.4 Implement `Digit` (carrying its shape) and `ShapeError::DigitOutOfRange`; verify the 3.3 tests pass

## 4. Digit symbols

- [x] 4.1 Write failing tests for digit → symbol: `1`/`6` on 6×6, `9` on 9×9, `0`/`9`/`A`/`B` on 12×12, `0`/`F` on 16×16, `Z` on 36×36; verify they fail
- [x] 4.2 Implement symbol conversion with `char::from_digit` (upper-cased); verify the 4.1 tests pass
- [x] 4.3 Write failing tests for parsing: round trip for every digit of all 25 shapes, `f` → 16 on 16×16, and rejection of `0` on 9×9, `G` on 16×16, `7` on 6×6, `.` and space; verify they fail
- [x] 4.4 Implement parsing and `SymbolError` (with `Display` and `Error`); verify the 4.3 tests pass

## 5. Board creation and cells

- [x] 5.1 Write failing tests: a 2×3-box board created with givens reports each given as `Given` and all other cells as `Empty`; a board with no givens is all `Empty`; two givens at one position fail with `DuplicateGiven`; a given made for another shape fails with `ShapeMismatch`; verify they fail
- [x] 5.2 Implement `Board`, `Cell`, `BoardError` (with `Display` and `Error`), `Board::new` and `cell()`; verify the 5.1 tests pass
- [x] 5.3 Add the `#[cfg(test)]` helper that builds a board from rows of symbols (`.` for empty) and a test that it matches a board built from explicit givens; verify it passes

## 6. Conflict detection

- [x] 6.1 Write failing tests for `conflicts()`: same digit twice in a row, in a column, and in a 2×3 box at (0,0) and (1,2) reports exactly those cells; a board without duplicates reports none; verify they fail
- [x] 6.2 Implement `conflicts()` by scanning rows, columns and boxes, returning positions in reading order without duplicates; verify the 6.1 tests pass
- [x] 6.3 Write a failing test that `Board::new` rejects the same digit given twice in a row with `ConflictingGivens` naming both positions; verify it fails
- [x] 6.4 Make `Board::new` reject conflicting givens using `conflicts()`; verify the 6.3 test passes

## 7. Entering and clearing digits

- [x] 7.1 Write failing tests: entering into an empty cell, replacing an entered digit, clearing an entered digit, entering or clearing a given fails with `GivenCellChanged` and leaves the given, a position or digit from another shape fails with `ShapeMismatch`, and a conflicting entry succeeds and shows up in `conflicts()` until cleared; verify they fail
- [x] 7.2 Implement `enter()` and `clear()`; verify the 7.1 tests pass

## 8. Solved check

- [x] 8.1 Write failing tests for `is_solved()` on a 2×3-box board: a complete board without conflicts is solved, a board with one empty cell is not, a full board with a conflict is not; verify they fail
- [x] 8.2 Implement `is_solved()`; verify the 8.1 tests pass

## 9. Final checks

- [x] 9.1 Verify `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` all pass, every public item has a doc comment, no game-logic module imports `gpui`, and no `9`, `3` or `81` is hard-coded outside tests

## Workflow follow-up

- Review the change with `/review-change`.
- Archive the change once it's reviewed and committed.
