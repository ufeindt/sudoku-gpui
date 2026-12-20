# Spec Delta

## Purpose

Defines what the game window shows for a session and how mouse and keyboard
input reach it, for every supported board shape.

## ADDED Requirements

### Requirement: Window opens on the first built-in puzzle
When the game starts, it SHALL open a window that shows the first built-in
puzzle with the top-left cell selected and the keyboard focus on the board.

#### Scenario: Start the game
- **WHEN** the game is launched
- **THEN** the window shows the 6×6 built-in puzzle and arrow keys move the
  selection without clicking first

### Requirement: Grid shows every cell with box borders
The window SHALL show an `n × n` grid of equal-size cells for a board of side
`n`. The lines between boxes SHALL be visibly thicker than the lines between
cells inside a box, following the shape's box height and width.

#### Scenario: Non-square boxes
- **WHEN** a 2×3-box puzzle is shown
- **THEN** a thick line runs below every second row and to the right of every
  third column, apart from the outer edge

### Requirement: Cells show their contents by kind
Each cell SHALL show its digit's symbol, or nothing if it is empty. Givens and
entered digits SHALL be styled differently, so the player can tell them
apart. The selected cell SHALL be highlighted.

#### Scenario: Given next to an entry
- **WHEN** a row holds a given and an entered digit
- **THEN** both show their symbols, in two different styles

#### Scenario: Symbols on a 16×16 board
- **WHEN** the 16×16 built-in puzzle is shown
- **THEN** its digits show as `0`–`9` and `A`–`F`

### Requirement: Conflicts are highlighted
Every cell the board reports as conflicting SHALL be marked with a distinct
conflict highlight, which also shows on the selected cell.

#### Scenario: Conflicting entry
- **WHEN** the player enters a digit that repeats one in the same box
- **THEN** both cells show the conflict highlight, and it goes away when the
  entry is cleared

### Requirement: Solved puzzle is announced
When the board is solved, the window SHALL show a "Solved!" message. Input
SHALL keep working after that.

#### Scenario: Last correct digit entered
- **WHEN** the player fills the last empty cell and the board is solved
- **THEN** the window shows "Solved!"

#### Scenario: Board changed after solving
- **WHEN** the player clears a cell of a solved board
- **THEN** the "Solved!" message is no longer shown

### Requirement: Mouse and keyboard drive the session
Clicking a cell SHALL select it. The arrow keys SHALL move the selection.
Typing a character SHALL be passed to the session as typed input. Backspace
and delete SHALL clear the selected cell.

#### Scenario: Click then type
- **WHEN** the player clicks an empty cell and types a valid symbol
- **THEN** that cell is selected and shows the entered symbol

#### Scenario: Arrow then delete
- **WHEN** the player presses the right arrow and then delete while the
  newly selected cell holds an entry
- **THEN** the selection has moved one cell right and that cell is empty

### Requirement: Picker switches between built-in puzzles
The window SHALL show one button per built-in puzzle, labeled with its name.
Choosing one SHALL start a new session from that puzzle, discarding the
current progress, with keyboard focus back on the board.

#### Scenario: Switch to the 9×9 puzzle
- **WHEN** the player has entered digits on the 6×6 puzzle and chooses the
  9×9 puzzle
- **THEN** the window shows the 9×9 puzzle with no entries and the top-left
  cell selected

#### Scenario: Restart the same puzzle
- **WHEN** the player chooses the puzzle that is already shown
- **THEN** the puzzle starts again with no entries
