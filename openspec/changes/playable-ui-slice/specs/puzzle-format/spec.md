# Spec Delta

## Purpose

Defines a plain-text format for a puzzle's givens, so puzzles can be written
by hand, shipped with the game and, later, saved and loaded.

## ADDED Requirements

### Requirement: Puzzle text holds one line per row
Puzzle text for a board of side `n` SHALL have exactly `n` rows, one per line,
from top to bottom. Each row SHALL have exactly `n` characters, from left to
right. Whitespace at the start or end of a line, and lines that are empty or
only whitespace, SHALL be ignored. The board shape is not part of the text; it
is passed in separately.

#### Scenario: Rows of a 6×6 puzzle
- **WHEN** six lines of six characters each are parsed for a 2×3-box shape
- **THEN** parsing succeeds and line `r`, character `c` describes the cell at
  row `r`, column `c`

#### Scenario: Indented text with blank lines
- **WHEN** puzzle text has leading spaces on each line and empty lines before
  and after the rows
- **THEN** it parses to the same board as the text without them

### Requirement: Cells are symbols or empty markers
Each character in a row SHALL be either `.`, meaning an empty cell, or a digit
symbol for the board's size, meaning a given with that digit. Symbols SHALL
follow the digit-symbols rules, letters in either case.

#### Scenario: Givens and empty cells
- **WHEN** `1.....` is the first row of a 6×6 puzzle
- **THEN** row 0, column 0 holds given 1 and the rest of row 0 is empty

#### Scenario: Hexadecimal givens
- **WHEN** a 16×16 puzzle has `0` and `f` in its first row
- **THEN** those cells hold givens 1 and 16

#### Scenario: Puzzle without givens
- **WHEN** every character of the text is `.`
- **THEN** parsing succeeds and every cell is empty

### Requirement: Malformed puzzle text is rejected
Parsing SHALL fail with an error that says what is wrong and where: the wrong
number of rows, a row of the wrong length (naming the row), or a character
that is neither `.` nor a symbol for the board's size (naming its row and
column).

#### Scenario: Too few rows
- **WHEN** five rows are parsed for a 6×6 board
- **THEN** parsing fails with an error giving the expected and actual row count

#### Scenario: Row too long
- **WHEN** row 2 of a 6×6 puzzle has seven characters
- **THEN** parsing fails with an error naming row 2

#### Scenario: Symbol beyond the board size
- **WHEN** a 6×6 puzzle contains `7` at row 1, column 4
- **THEN** parsing fails with an error naming row 1, column 4

### Requirement: Parsed givens follow the board rules
Parsing SHALL fail when the givens break a Sudoku rule, with the same
conflicting positions the board model reports.

#### Scenario: Two equal givens in a box
- **WHEN** a 2×3-box puzzle has `1` at row 0, column 0 and at row 1, column 2
- **THEN** parsing fails with an error naming both positions
