# board-model Specification

## Purpose

Represents a Sudoku board of any supported box shape, tracks the givens and the
player's entries, and reports rule conflicts and whether the puzzle is solved.

## Requirements

### Requirement: Board shape from box dimensions
A board shape SHALL be defined by its box height (`box_rows`) and box width
(`box_cols`), each between 2 and 6 inclusive. The side length SHALL be
`n = box_rows * box_cols`. Any other dimension SHALL be rejected with an error.

#### Scenario: Square boxes
- **WHEN** a shape is created with 3×3 boxes
- **THEN** the side length is 9

#### Scenario: Non-square boxes
- **WHEN** a shape is created with 2×3 boxes
- **THEN** the side length is 6, and each box is 2 rows high and 3 columns wide

#### Scenario: Smallest and largest shapes
- **WHEN** shapes are created with 2×2 and with 6×6 boxes
- **THEN** their side lengths are 4 and 36

#### Scenario: Box dimension too small
- **WHEN** a shape is created with a box dimension of 1
- **THEN** creation fails with an error naming the invalid dimension

#### Scenario: Box dimension too large
- **WHEN** a shape is created with a box dimension of 7
- **THEN** creation fails with an error naming the invalid dimension

### Requirement: Box orientation is preserved
A shape with `a×b` boxes and a shape with `b×a` boxes SHALL be distinct when
`a ≠ b`, and SHALL assign cells to different boxes.

#### Scenario: 2×3 versus 3×2
- **WHEN** shapes are created with 2×3 boxes and with 3×2 boxes
- **THEN** the shapes are not equal, and the cell at row 2, column 0 is in a
  different box from row 0, column 0 in the 2×3 shape but in the same box in
  the 3×2 shape

### Requirement: Board shape exposes its boxes
A shape SHALL report which box a cell belongs to. Boxes SHALL be numbered
`0..n` in reading order (left to right, then top to bottom).

#### Scenario: Box numbering for 2×3 boxes
- **WHEN** the box of each cell in a 2×3-box shape is requested
- **THEN** row 0 column 0 is in box 0, row 0 column 3 is in box 1, row 2
  column 0 is in box 2, and row 5 column 5 is in box 5

### Requirement: Positions are validated against the shape
A position SHALL be a row and a column, each in `0..n` for its shape. A
position outside the board SHALL be rejected with an error.

#### Scenario: Valid position
- **WHEN** a position at row 5, column 5 is created for a 6×6 board
- **THEN** creation succeeds

#### Scenario: Position outside the board
- **WHEN** a position at row 6, column 0 is created for a 6×6 board
- **THEN** creation fails with an out-of-range error

### Requirement: Digits are validated against the shape
A digit SHALL be a value in `1..=n` for its shape. Any other value SHALL be
rejected with an error.

#### Scenario: Highest digit
- **WHEN** digit 6 is created for a 6×6 board
- **THEN** creation succeeds

#### Scenario: Digit too large
- **WHEN** digit 7 is created for a 6×6 board
- **THEN** creation fails with an out-of-range error

#### Scenario: Zero is not a digit
- **WHEN** digit 0 is created for any board
- **THEN** creation fails with an out-of-range error

### Requirement: Cells are empty, given or entered
Each cell SHALL be in exactly one state: empty, holding a given digit (part of
the puzzle), or holding a digit entered by the player.

#### Scenario: New board cells
- **WHEN** a board is created with givens
- **THEN** each cell with a given reports that given digit and that it is a
  given, and every other cell reports that it is empty

### Requirement: Puzzle creation from givens
A board SHALL be created from a shape and a set of givens, each a position and
a digit valid for that shape. Creation SHALL fail if two givens share a
position or if the givens break a Sudoku rule.

#### Scenario: Valid givens
- **WHEN** a 2×3-box board is created with givens that don't conflict
- **THEN** creation succeeds and the board holds exactly those givens

#### Scenario: Conflicting givens
- **WHEN** a board is created with the same digit given twice in one row
- **THEN** creation fails with an error naming the conflicting positions

#### Scenario: Duplicate position
- **WHEN** a board is created with two givens at the same position
- **THEN** creation fails with an error naming that position

#### Scenario: No givens
- **WHEN** a board is created with no givens
- **THEN** creation succeeds and every cell is empty

### Requirement: Player enters and clears digits
The player SHALL be able to enter a digit into, or clear, any cell that does
not hold a given. Entering a digit into a cell that already holds an entered
digit SHALL replace it. Changing a given SHALL fail with an error and leave
the board unchanged.

#### Scenario: Enter a digit
- **WHEN** the player enters digit 4 into an empty cell
- **THEN** that cell holds 4 as an entered digit

#### Scenario: Replace an entered digit
- **WHEN** the player enters digit 2 into a cell that holds an entered 4
- **THEN** that cell holds 2 as an entered digit

#### Scenario: Clear an entered digit
- **WHEN** the player clears a cell that holds an entered digit
- **THEN** that cell is empty

#### Scenario: Changing a given is refused
- **WHEN** the player enters a digit into, or clears, a cell holding a given
- **THEN** the action fails with an error and the cell still holds the given

### Requirement: Conflicting entries are allowed
Entering a digit SHALL succeed even when the same digit already appears in the
cell's row, column or box. The board SHALL report the conflict instead.

#### Scenario: Enter a conflicting digit
- **WHEN** the player enters a digit that already appears in the same row
- **THEN** the entry succeeds and both cells are reported as conflicting

### Requirement: Conflict detection
The board SHALL report every cell whose digit also appears in another cell of
the same row, column or box, whether the digits are givens or entries.

#### Scenario: Conflict in a column
- **WHEN** the same digit is in two cells of one column
- **THEN** both cells are reported as conflicting, and no other cells are

#### Scenario: Conflict in a non-square box
- **WHEN** on a 2×3-box board the same digit is in row 0 column 0 and row 1
  column 2, which share a box but no row or column
- **THEN** both cells are reported as conflicting

#### Scenario: Conflict resolved
- **WHEN** one of two conflicting entered digits is cleared
- **THEN** no cells are reported as conflicting

### Requirement: Solved check
The board SHALL report that it is solved exactly when every cell holds a
digit and no cell is in conflict.

#### Scenario: Correctly completed board
- **WHEN** every cell of a 2×3-box board is filled with no conflicts
- **THEN** the board reports that it is solved

#### Scenario: Board with an empty cell
- **WHEN** a board has at least one empty cell
- **THEN** the board reports that it is not solved

#### Scenario: Full board with a conflict
- **WHEN** every cell is filled but two cells conflict
- **THEN** the board reports that it is not solved
