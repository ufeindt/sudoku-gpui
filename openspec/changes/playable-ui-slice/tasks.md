# Tasks

## 1. Puzzle format

- [ ] 1.1 Write failing tests in `puzzle.rs` for parsing rows of a 2×3-box puzzle (givens at the right positions, `.` as empty, all-empty puzzle), and watch them fail with `cargo test`
- [ ] 1.2 Implement `parse_puzzle` and `PuzzleError` (with `Display` and `Error`) so the 1.1 tests pass, with doc comments on every public item
- [ ] 1.3 Write failing tests for indented text with blank lines and for hexadecimal givens (`0`, `f`) on a 16×16 board, then make them pass
- [ ] 1.4 Write failing tests for each malformed case (too few rows, row 2 too long, `7` at row 1 column 4 on 6×6, equal givens in a 2×3 box) that check the error names the row/column or positions, then make them pass
- [ ] 1.5 Switch `test_support::board_from_rows` to use `parse_puzzle` (or replace its callers), and verify `cargo test` stays green

## 2. Built-in puzzles

- [ ] 2.1 Write failing tests in `puzzle/builtin.rs` that the list has 2×3, 3×3, 4×4 puzzles in that order with names stating 6×6, 9×9, 16×16, and watch them fail
- [ ] 2.2 Write failing tests that each built-in puzzle loads, has at least one given and one empty cell, is not solved, and is solved after entering its solution into the empty cells
- [ ] 2.3 Add `BuiltinPuzzle`, `load()` and `builtin_puzzles()` with the three hand-written puzzles and solutions (adding `PuzzleError::Shape`), and verify the 2.1 and 2.2 tests pass

## 3. Game session

- [ ] 3.1 Write failing tests in `game.rs` that a new session holds the puzzle with row 0, column 0 selected, and that selecting a cell works while a position from another shape fails and keeps the selection
- [ ] 3.2 Implement `Game::new`, `board`, `selection`, `select` and `GameError` so the 3.1 tests pass
- [ ] 3.3 Write failing tests for moving the selection (right from the origin, down on a 2×3 board across a box edge, staying put at the top-left and bottom-right corners)
- [ ] 3.4 Implement `Direction` and `move_selection` so the 3.3 tests pass
- [ ] 3.5 Write failing tests for `type_char` (`4` on 6×6, `b` on 16×16, `7` and `x` ignored on 6×6, typing into a given ignored, conflicting entry kept and reported) and for `clear` (entry cleared, given untouched)
- [ ] 3.6 Implement `type_char` and `clear` so the 3.5 tests pass, and export `game` and `puzzle` from `lib.rs` with module docs

## 4. UI foundation

- [ ] 4.1 Add gpui's `test-support` feature under `[dev-dependencies]` (approved) and verify `cargo test` still builds
- [ ] 4.2 Spike: replace the stub `main` with a window from `ui::run()` that shows the first built-in puzzle's side length and reacts to one key binding, and verify by `cargo run` that it opens and responds (update design.md if the gpui API differs from the plan)
- [ ] 4.3 Write failing unit tests for `cell_style` on a 2×3 puzzle: given/entered/empty kind, selection, conflict marking, thick right edge after columns 2 (not 5) and thick bottom edge after rows 1 and 3 (not 5)
- [ ] 4.4 Implement `CellStyle` and `cell_style` so the 4.3 tests pass

## 5. Board view and input

- [ ] 5.1 Render the picker, the grid of cells styled from `cell_style` and the "Solved!" banner from `SudokuApp`, and verify by `cargo run` that the 6×6, 9×9 and 16×16 puzzles show correct box borders and symbols
- [ ] 5.2 Write failing `#[gpui::test]` tests: arrow keys move the selection with focus on the board at startup, typed `4` enters a digit, backspace and delete clear, a click selects the clicked cell
- [ ] 5.3 Add the actions, key bindings, `on_key_down` typing (ignoring control/platform modifiers) and cell click handlers so the 5.2 tests pass
- [ ] 5.4 Write failing `#[gpui::test]` tests: choosing the 9×9 puzzle discards entries and resets the selection, choosing the current puzzle restarts it, arrow keys work right after switching, "Solved!" shows after the last cell and goes away after a clear
- [ ] 5.5 Implement the picker handlers (new `Game`, refocus the board, error text if a puzzle fails to load) and the solved state so the 5.4 tests pass

## 6. Integration check

- [ ] 6.1 Play each built-in puzzle by hand with `cargo run`: click, arrows, typing (including lowercase hex on 16×16), clearing, a conflict highlight appearing and disappearing, and "Solved!" on the 6×6 puzzle
- [ ] 6.2 Verify `cargo test`, `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` all pass, and `openspec validate playable-ui-slice` reports no errors

## Workflow follow-up

- Open a PR from `feat/playable-ui-slice` titled `feat(ui): add playable board view with built-in puzzles`.
- After merge, archive the change and update `docs/roadmap.md` to mark the slice done.
