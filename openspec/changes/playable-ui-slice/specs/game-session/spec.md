# Spec Delta

## Purpose

Represents a puzzle being played: the board, the cell the player has
selected, and how player actions (moving, typing, clearing) change them,
independent of any user interface.

## ADDED Requirements

### Requirement: A session starts from a puzzle
A game session SHALL be created from a board. It SHALL expose that board, and
it SHALL start with the top-left cell (row 0, column 0) selected.

#### Scenario: New session
- **WHEN** a session is started from a 2×3-box puzzle
- **THEN** the session's board equals the puzzle and row 0, column 0 is
  selected

### Requirement: Player selects a cell
The player SHALL be able to select any cell of the board, given or not.
Selecting a position made for another shape SHALL fail with an error and keep
the current selection.

#### Scenario: Select a cell
- **WHEN** the player selects row 4, column 2 on a 6×6 board
- **THEN** row 4, column 2 is selected

#### Scenario: Position from another shape
- **WHEN** the player selects a position made for a 9×9 board in a 6×6
  session
- **THEN** selecting fails with an error and the selection is unchanged

### Requirement: Selection moves one cell at a time and stops at the edges
Moving the selection up, down, left or right SHALL select the neighboring
cell in that direction. At the edge of the board, moving further in that
direction SHALL keep the selection where it is.

#### Scenario: Move right
- **WHEN** row 0, column 0 is selected and the selection moves right
- **THEN** row 0, column 1 is selected

#### Scenario: Move down on a non-square-box board
- **WHEN** row 1, column 3 of a 2×3-box board is selected and the selection
  moves down
- **THEN** row 2, column 3 is selected

#### Scenario: Stop at the top-left corner
- **WHEN** row 0, column 0 is selected and the selection moves up or left
- **THEN** row 0, column 0 is still selected

#### Scenario: Stop at the bottom-right corner
- **WHEN** the last cell of a 6×6 board is selected and the selection moves
  down or right
- **THEN** the last cell is still selected

### Requirement: Typing a symbol enters its digit
Typing a character SHALL enter the digit it stands for, under the
digit-symbols rules for the board's size, into the selected cell. A character
that is not a symbol for the board's size, or typing into a given, SHALL leave
the board unchanged and SHALL NOT be reported as an error.

#### Scenario: Type a digit on a 6×6 board
- **WHEN** an empty cell is selected on a 6×6 board and the player types `4`
- **THEN** the cell holds 4 as an entered digit

#### Scenario: Type a hexadecimal letter
- **WHEN** an empty cell is selected on a 16×16 board and the player types `b`
- **THEN** the cell holds digit 12 as an entered digit

#### Scenario: Character that is not a symbol
- **WHEN** the player types `7` or `x` on a 6×6 board
- **THEN** the board is unchanged

#### Scenario: Typing into a given
- **WHEN** a given is selected and the player types a valid symbol
- **THEN** the cell still holds the given

#### Scenario: Conflicting entry is kept
- **WHEN** the player types a digit that already appears in the selected
  cell's row
- **THEN** the cell holds the entered digit and both cells are reported as
  conflicting

### Requirement: Player clears the selected cell
Clearing SHALL empty the selected cell if it holds an entered digit. Clearing
an empty cell or a given SHALL leave the board unchanged and SHALL NOT be
reported as an error.

#### Scenario: Clear an entry
- **WHEN** the selected cell holds an entered digit and the player clears it
- **THEN** the cell is empty

#### Scenario: Clear a given
- **WHEN** a given is selected and the player clears it
- **THEN** the cell still holds the given
