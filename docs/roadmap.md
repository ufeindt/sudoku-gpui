# Roadmap

The planned order of work, and the open decisions and risks for each step.
Each step becomes its own OpenSpec change when it's next. Requirements are
written then, not ahead of time. This file records order and open
questions only.

## Order

```
  [done] core-board-model
            |
            v
  [next] playable-ui-slice  (UI with hand-written puzzles)
            |
            v
         solver  ------------------>  generator
            |                            |
            v                            v
         pencil marks               "New game": pick a shape
            |                       (and difficulty), generate,
            v                       play; 5x5 and 6x6 boxes in the UI
         undo / redo
            |
            v
         save / load
```

## Steps

### playable-ui-slice (in progress)
A GPUI window with built-in puzzles for 2×3, 3×3 and 4×4 boxes, a public
puzzle text format, and a game session (selection and input) in the logic
layer. See `openspec/changes/playable-ui-slice/`.

### Solver
Solve a puzzle and count its solutions up to 2, so it can tell
"unique / several / none" apart.
- Risk: plain backtracking is instant on 9×9 but can be far too slow on
  25×25 and 36×36. Expect to need candidate bitsets and the
  minimum-remaining-values heuristic from the start.
- Gives the built-in puzzles a uniqueness test, which they don't have yet.

### Generator
Fill a random complete grid, then remove givens while the solution stays
unique.
- Decision needed: a seedable RNG means adding a dependency (e.g. `rand`)
  or writing a small PRNG ourselves. Ask before adding a dependency.
- Risk: proving uniqueness after every removal on 36×36 may be too slow.
  Options: a time budget, fewer removal attempts on big boards, or a softer
  guarantee. Decide this before the UI depends on it.
- Open question: how difficulty is defined (given count vs. the solving
  techniques needed).

### New game flow
Pick any shape from 2×2 to 6×6 boxes, generate, play. Replaces the
built-in puzzle picker.
- Needs the grid to scale to the window: a 36×36 board doesn't fit at a
  fixed cell size.

### Pencil marks
Candidate notes per cell, shown as a small grid inside the cell. Laying
them out for up to 36 candidates is a layout question of its own.

### Undo / redo
A history of session actions. It fits naturally on the game session from
the UI slice.

### Save / load
Builds on the puzzle text format. It will need a shape header and a way to
tell givens and entered digits apart (and pencil marks, if they exist by
then).
