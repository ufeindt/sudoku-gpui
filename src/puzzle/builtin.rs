//! The hand-picked puzzles the game ships with.

use super::{PuzzleError, parse_puzzle};
use crate::board::{Board, Shape};

/// A puzzle that ships with the game, together with its solution.
#[derive(Debug, Clone, Copy)]
pub struct BuiltinPuzzle {
    /// The name shown to the player.
    pub name: &'static str,
    /// The height of each box, in cells.
    pub box_rows: u8,
    /// The width of each box, in cells.
    pub box_cols: u8,
    /// The givens, in the format of [`parse_puzzle`].
    pub givens: &'static str,
    /// The completed board, in the format of [`parse_puzzle`].
    pub solution: &'static str,
}

impl BuiltinPuzzle {
    /// The puzzle as a board, ready to be played.
    ///
    /// # Errors
    ///
    /// Returns a [`PuzzleError`] if the box shape or the givens are invalid,
    /// which the tests rule out for every puzzle from [`builtin_puzzles`].
    pub fn load(&self) -> Result<Board, PuzzleError> {
        let shape = Shape::new(self.box_rows, self.box_cols).map_err(PuzzleError::Shape)?;
        parse_puzzle(shape, self.givens)
    }
}

/// The built-in puzzles, from the smallest board to the largest.
pub fn builtin_puzzles() -> &'static [BuiltinPuzzle] {
    &PUZZLES
}

static PUZZLES: [BuiltinPuzzle; 3] = [
    BuiltinPuzzle {
        name: "6×6",
        box_rows: 2,
        box_cols: 3,
        givens: "
            64....
            .1.54.
            5..42.
            .2..6.
            43...1
            1.2.3.",
        solution: "
            645312
            213546
            561423
            324165
            436251
            152634",
    },
    BuiltinPuzzle {
        name: "9×9",
        box_rows: 3,
        box_cols: 3,
        givens: "
            53..7....
            6..195...
            .98....6.
            8...6...3
            4..8.3..1
            7...2...6
            .6....28.
            ...419..5
            ....8..79",
        solution: "
            534678912
            672195348
            198342567
            859761423
            426853791
            713924856
            961537284
            287419635
            345286179",
    },
    BuiltinPuzzle {
        name: "16×16",
        box_rows: 4,
        box_cols: 4,
        givens: "
            3.A.1.B9E0.25.6.
            ......6.A8.7F..1
            ..1.E..0C...7..A
            .4C5A.3.19B.20D.
            173.B.E...C4.5A.
            ..D468A.....0F.B
            E..0...265..9713
            A5.8.9.7B.E.....
            9A7.FB.1.E4D.C..
            .C...3.A.10..E42
            4E.D5.8.7A...1..
            ...B2D..5C...A97
            5.4.8A7....1.B20
            ..8A91F..B2E.D5.
            .3910E.B4.5.A..8
            ...E4C..8...13.9",
        solution: "
            38A71FB9E0D2546C
            D0E2C564A837F9B1
            B91FE2D0C465783A
            64C5A73819BF20DE
            1739B0EFD2C485A6
            C2D468A537190FEB
            EFB0D4C265A89713
            A5683917BFE042CD
            9A73FB012E4D6C85
            8C56739AF10BDE42
            4E2D568C7A93B10F
            01FB2D4E5C863A97
            5D4C8A7693F1EB20
            768A91F30B2ECD54
            F3910E2B4D5CA678
            2B0E4C5D867A13F9",
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Cell;

    #[test]
    fn lists_starter_shapes_named_by_board_size() {
        let listed: Vec<_> = builtin_puzzles()
            .iter()
            .map(|puzzle| (puzzle.box_rows, puzzle.box_cols, puzzle.name))
            .collect();
        assert_eq!(listed, [(2, 3, "6×6"), (3, 3, "9×9"), (4, 4, "16×16")]);
    }

    #[test]
    fn every_puzzle_loads_partly_filled_and_unsolved() {
        for puzzle in builtin_puzzles() {
            let board = puzzle.load().unwrap();
            let empty = board
                .shape()
                .positions()
                .filter(|&at| board.cell(at) == Ok(Cell::Empty))
                .count();
            assert!(empty > 0, "{}", puzzle.name);
            assert!(empty < board.shape().cell_count(), "{}", puzzle.name);
            assert!(!board.is_solved(), "{}", puzzle.name);
        }
    }

    #[test]
    fn every_solution_completes_its_puzzle() {
        for puzzle in builtin_puzzles() {
            let mut board = puzzle.load().unwrap();
            let shape = board.shape();
            let solution = parse_puzzle(shape, puzzle.solution).unwrap();
            for at in shape.positions() {
                let Cell::Given(digit) = solution.cell(at).unwrap() else {
                    panic!("{}: solution has a gap at {at:?}", puzzle.name);
                };
                match board.cell(at).unwrap() {
                    Cell::Given(given) => assert_eq!(given, digit, "{}", puzzle.name),
                    _ => board.enter(at, digit).unwrap(),
                }
            }
            assert!(board.is_solved(), "{}", puzzle.name);
        }
    }
}
