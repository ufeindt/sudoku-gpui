# Design

## Context

The library (`src/lib.rs`) has `board` and `symbols` and doesn't use `gpui`.
`src/main.rs` is a stub. `gpui` 0.3 and `gpui_platform` are dependencies
already. Its examples show the pieces this change needs: `actions!` with
`KeyBinding`, `track_focus`/`FocusHandle`, `on_key_down` with
`Keystroke::key_char`, and `TestAppContext`/`VisualTestContext` with
`simulate_keystrokes`, `simulate_input` and `simulate_click`. The test context
is behind gpui's `test-support` feature.

The specs define the behavior: `puzzle-format`, `builtin-puzzles`,
`game-session` and `board-view`.

## Goals / Non-Goals

**Goals:**
- All game behavior in the slice (parsing, selection, typing, clearing) lives
  in the library and is covered by unit tests on a 2×3 shape, plus 16×16
  cases for hexadecimal input.
- The GPUI layer only renders a `Game` and turns events into `Game` calls.
- The layout is computed from the shape, with no per-size code.

**Non-Goals:**
- Visual polish, themes, or scaling the grid to the window. Cells have a
  fixed size; a 16×16 board is about 640 px wide.
- Testing pixel output. UI tests check state after simulated input, not
  rendering.

## Decisions

### Library modules
Following the existing `module.rs` + `module/` layout:

- `puzzle.rs`: `parse_puzzle(shape, text) -> Result<Board, PuzzleError>` and
  `PuzzleError`.
- `puzzle/builtin.rs`: `BuiltinPuzzle` and `builtin_puzzles()`.
- `game.rs`: `Game`, `Direction`, `GameError`.

*Alternative:* put the parser on `Board` as `Board::parse`. Rejected: the
text format will grow (a shape header, entered digits for saving), and it
should change on its own without `board.rs` growing.

### Puzzle parsing
Lines are trimmed and blank lines dropped, so puzzles can be indented raw
string literals in source. Each remaining character is `.` or goes through
`symbols::from_symbol`, and the givens go to `Board::new`, so the board's
conflict check is the only rule check.

`PuzzleError`:
- `RowCount { expected, actual }`
- `RowLength { row, expected, actual }`
- `InvalidSymbol { row, col, symbol }`
- `Board(BoardError)` for conflicting givens (wraps the board's error so the
  positions match exactly)

`test_support::board_from_rows` becomes a thin wrapper over `parse_puzzle`,
or its callers switch to it directly. Either way there's one parser.

### Built-in puzzles
`BuiltinPuzzle { name: &'static str, box_rows: u8, box_cols: u8, givens:
&'static str, solution: &'static str }` in a `static` slice.
`BuiltinPuzzle::load() -> Result<Board, PuzzleError>` creates the shape and
parses the givens. `PuzzleError` also gets a `Shape(ShapeError)` variant for
this.

Storing raw box dimensions instead of a `Shape` avoids making
`Shape::new` a `const fn` (its range check uses `RangeInclusive::contains`,
which isn't const) or using `expect` in a static. Tests guarantee that every
built-in puzzle loads, so the `Result` never fails in practice, and the UI
still handles it without panicking.

The solution string is used only by the "solution completes the puzzle" test
for now. Uniqueness can't be checked until a solver exists; hand-written
puzzles are picked from known-unique 6×6 and 9×9 puzzles, and the 16×16 one is
made by removing givens from a pattern-built solution. See Risks.

### Game session
```
Game {
    board: Board,
    selection: Position,
}

Game::new(board) -> Game                    // selection = (0, 0)
game.board() -> &Board
game.selection() -> Position
game.select(Position) -> Result<(), GameError>   // ShapeMismatch
game.move_selection(Direction)              // Up/Down/Left/Right, clamps
game.type_char(char)                        // from_symbol, then enter
game.clear()                                // clears entries only
```

`type_char` and `clear` return `()`. The spec says ignored input isn't an
error, and the view has nothing useful to do with "nothing happened". Inside,
they call `Board::enter`/`Board::clear` and drop `GivenCellChanged`. That
error, and `ShapeMismatch`, can't come from a selection the game validated
itself.

Row 0, column 0 always exists (the smallest side is 4), so creating it in
`Game::new` gets a comment explaining why it can't fail, rather than an
error path.

*Alternative:* keep the selection in the view. Rejected: edge clamping and
"typing into a given does nothing" are rules, and CLAUDE.md keeps rules out
of views.

### GPUI layer (binary only)
```
main.rs ----> ui.rs: run() opens the window, registers key bindings
               |
               v
          SudokuApp (Entity, Render)
            game: Result<Game, PuzzleError>
            puzzle: usize            // index into builtin_puzzles()
            focus_handle: FocusHandle
               |
   render: [picker buttons] [Solved! banner?] [grid]
               |
   grid: one div per row, one div per cell, sized by side()
```

- Key bindings in the `Board` context: `up`/`down`/`left`/`right` to
  `MoveUp`… actions, `backspace`/`delete` to `ClearCell`. Typing goes
  through `on_key_down`. When the keystroke has a `key_char` and no
  control/platform modifier, its first char goes to `game.type_char`.
  Arrow keys and backspace have no `key_char`, so the two paths don't
  overlap.
- Each cell has `on_mouse_down` that calls `game.select(position)`.
- Cell styling is computed by a plain function in the UI module, with no
  gpui types:
  `cell_style(game, conflicts, position) -> CellStyle { kind:
  Given|Entered|Empty, selected, conflict, thick_right, thick_bottom }`.
  It's unit-tested directly, which covers the 2×3 box-border orientation
  and conflict marking without rendering.
  `conflicts()` is called once per render, collected into a set and passed
  in, rather than called once per cell.
- A thick edge goes on the right of column `c` when `(c + 1) % box_cols == 0`
  and it isn't the last column, and on the bottom of row `r` when
  `(r + 1) % box_rows == 0` and it isn't the last row. The outer border
  comes from the grid container.
- Choosing a picker button replaces `game` with `Game::new(puzzle.load())`
  and refocuses the board. If loading fails, the window shows the error text
  instead of the grid.

- In gpui 0.3.0, `App::open_window` returns a `Task`, so `run()` awaits it in
  a spawned task and quits if the window can't be opened.

### UI tests
Integration-style `#[gpui::test]` tests in the UI module use
`VisualTestContext`. They simulate arrow keys, `simulate_input("4")`,
`backspace` and clicks, then read the `Game` state from the entity. This
needs `gpui = { version = "0.3.0", features = ["test-support"] }` under
`[dev-dependencies]`. It only enables a feature on an existing dependency.
The user has approved adding it (task 4.1).

## Risks / Trade-offs

- [Hand-written puzzles might have more than one solution] → Acceptable for
  the slice. The game checks rules, not a stored answer, so any valid
  completion counts as solved. A uniqueness check comes with the solver
  (roadmap).
- [Hand-writing a 16×16 puzzle is error-prone] → The solution string and the
  "solution completes the puzzle" test catch typos in givens and solution.
- [gpui 0.3 API differs from its examples] → Task 4.2 starts with a minimal
  window and one key binding before building the grid. If something
  blocks, the design is updated before going on.
- [Focus is lost after clicking a picker button, so arrows stop working] →
  The spec requires focus back on the board, and a UI test checks arrows
  right after switching puzzles.
- [`key_char` with modifiers (e.g. ctrl-4) is treated as typing] → Ignore
  keystrokes with control or platform modifiers; shift is allowed for
  uppercase letters.
