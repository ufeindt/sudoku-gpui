# Design

## Context

The crate is a binary with an empty `src/main.rs` and depends only on `gpui`
and `gpui_platform`. CLAUDE.md requires the game logic to live in modules that
don't use `gpui`, to use newtypes for digits and positions, to avoid
hard-coded sizes, and to add no dependencies without asking. Board sizes are
chosen at runtime (the player picks one), so sizes can't be compile-time
constants.

## Goals / Non-Goals

**Goals:**
- A small, fully unit-tested API that makes invalid digits, positions and
  shapes impossible to construct.
- One code path for every box shape; no special cases for 9×9.

**Non-Goals:**
- Performance tuning. The largest board has 1296 cells, so simple
  full-board scans are fast enough.
- A text format for whole puzzles. Tests use a private helper instead (see
  below); a public format can come with saving and loading.

## Decisions

### Library crate layout
Add `src/lib.rs` so the logic is a library the binary (and later the GPUI
layer) uses. Modules, using the `module.rs` + `module/` layout rather than
`mod.rs`:

- `board.rs`: `Board`, `Cell`, `BoardError`
- `board/shape.rs`: `Shape`, `ShapeError`
- `board/position.rs`: `Position`
- `board/digit.rs`: `Digit`
- `symbols.rs`: digit ↔ character conversion, `SymbolError`

*Alternative:* everything in `main.rs` until it grows. Rejected: the GPUI
layer must not see internals, and a library makes the boundary explicit now.

### Shape type
`Shape { box_rows: u8, box_cols: u8 }`, created only through
`Shape::new(box_rows, box_cols) -> Result<Shape, ShapeError>`, which checks the
2–6 range. It is `Copy` and provides `side()` and `cell_count()`. A
position reports its own box with `Position::box_index()`: since a position
carries its shape (see below), this can't be asked with the wrong shape. `u8` is enough: the largest value is 36 (side and
digits); cell indices use `usize`.

Box index for a cell: `(row / box_rows) * (side / box_cols) + col / box_cols`.

### Digits and positions carry their shape
`Digit { shape, value }` and `Position { shape, row, col }` store the `Shape`
they were validated against. They are created through
`shape.digit(value)` and `shape.position(row, col)`, which return a `Result`.

This keeps each value self-checking: a `Digit` knows its symbol without an
extra argument, and the board can reject a value made for a different shape
with a clear error instead of silently misreading it. `Shape` is 2 bytes, so
the cost is negligible.

*Alternatives:* plain validated numbers re-checked by the board on every call
(easy to forget a check); const generics per size (sizes are chosen at
runtime, so this would need a dispatch over all 25 shapes).

### Board storage
`Board { shape, cells: Vec<Cell> }`, row-major, length `side²`, with
`enum Cell { Empty, Given(Digit), Entered(Digit) }`.

Public operations:
- `Board::new(shape, givens: impl IntoIterator<Item = (Position, Digit)>)`
- `cell(Position) -> Result<Cell, BoardError>` (fails with `ShapeMismatch`
  for a position made for another shape)
- `enter(Position, Digit) -> Result<(), BoardError>`
- `clear(Position) -> Result<(), BoardError>`
- `conflicts() -> Vec<Position>` (reading order, each position once)
- `is_solved() -> bool`

### Conflict detection is computed on demand
`conflicts()` scans all `3 * side` units (rows, columns, boxes) and marks
every cell whose digit appears more than once in a unit. At most 3 × 1296
cell visits, trivial per frame.

*Alternative:* keep conflict counts updated on every edit. Rejected: more
state to keep consistent for no measurable gain at these sizes.

`Board::new` uses the same scan to reject conflicting givens, so there is one
implementation of the rules.

### Errors
Hand-written error enums per module, each implementing `Display` and
`std::error::Error` (no `thiserror`, per the no-new-dependencies rule):

- `ShapeError::BoxDimensionOutOfRange { box_rows, box_cols }`
- `ShapeError::PositionOutOfRange { row, col }`, `ShapeError::DigitOutOfRange { value }`
- `BoardError::ShapeMismatch`, `BoardError::GivenCellChanged(Position)`,
  `BoardError::DuplicateGiven(Position)`,
  `BoardError::ConflictingGivens(Vec<Position>)`
- `SymbolError::NotASymbol { symbol, side }`

### Symbol conversion
Use the standard library's base-36 helpers: `char::from_digit(v, 36)` (then
upper-cased) and `char::to_digit(36)`, which already accepts either letter
case. For `side > 9` the symbol value is `digit - 1`; for `side ≤ 9` it is
`digit`. Parsing then validates the result against the shape, which rejects
`0` on small boards and `G` on a 16×16 board.

### Test helper
A `#[cfg(test)]` helper builds a board from rows of symbols, with `.` for
empty cells (e.g. `["12....", "......", …]`), using the symbol parser. This
keeps 6×6 and larger test boards readable.

## Risks / Trade-offs

- [A `Digit` or `Position` from one shape used with a board of another] →
  The board compares shapes and returns `BoardError::ShapeMismatch`; covered
  by a test.
- [Storing the shape in every value repeats data] → Accepted: 2 bytes per
  value buys self-validation.
- [Swapping `box_rows` and `box_cols` somewhere silently gives a valid but
  wrong board] → Every board test uses a non-square shape (2×3) and the
  2×3 vs 3×2 scenario checks orientation explicitly.
