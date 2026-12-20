# Spec Delta

## Purpose

Provides the hand-written puzzles the game ships with, until a puzzle
generator exists, covering square and non-square boxes and both symbol sets.

## ADDED Requirements

### Requirement: Built-in puzzles cover the starter shapes
The game SHALL ship exactly one built-in puzzle for each of these box shapes,
in this order: 2×3 (6×6 board), 3×3 (9×9 board) and 4×4 (16×16 board). Each
puzzle SHALL have a name for the picker that states its board size.

#### Scenario: List of built-in puzzles
- **WHEN** the built-in puzzles are listed
- **THEN** there are three, with 2×3, 3×3 and 4×4 boxes in that order, named
  for their 6×6, 9×9 and 16×16 boards

### Requirement: Built-in puzzles are valid
Every built-in puzzle SHALL parse without error, SHALL have at least one
given and at least one empty cell, and SHALL come with a solution: a full
board with no conflicts that agrees with every given.

#### Scenario: Puzzle parses and starts unsolved
- **WHEN** each built-in puzzle is loaded
- **THEN** it parses without error and is not solved

#### Scenario: Solution completes the puzzle
- **WHEN** the digits of a built-in puzzle's solution are entered into every
  empty cell of that puzzle
- **THEN** the board reports that it is solved
