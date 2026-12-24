//! The plain-text format for a puzzle's givens.
//!
//! A puzzle for a board of side `n` is `n` lines of `n` characters each, one
//! line per row from top to bottom. Each character is [`EMPTY_MARKER`] for an
//! empty cell or a digit symbol (see [`crate::symbols`]) for a given.
//! Whitespace around a line and blank lines are ignored. The board's shape is
//! not part of the text.

mod builtin;

use std::fmt;

use crate::board::{Board, BoardError, Digit, Position, Shape, ShapeError};
use crate::symbols::from_symbol;
pub use builtin::{BuiltinPuzzle, builtin_puzzles};

/// The character that marks an empty cell in puzzle text.
pub const EMPTY_MARKER: char = '.';

/// Parses `text` into a board of `shape` whose filled cells are givens.
///
/// # Errors
///
/// - [`PuzzleError::RowCount`] unless there is one line per row.
/// - [`PuzzleError::RowLength`] if a line has the wrong number of characters.
/// - [`PuzzleError::InvalidSymbol`] for a character that is neither
///   [`EMPTY_MARKER`] nor a symbol for the board's size.
/// - [`PuzzleError::Board`] if the givens break a Sudoku rule.
pub fn parse_puzzle(shape: Shape, text: &str) -> Result<Board, PuzzleError> {
    let side = usize::from(shape.side());
    let lines: Vec<&str> = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    if lines.len() != side {
        return Err(PuzzleError::RowCount {
            expected: side,
            actual: lines.len(),
        });
    }
    let mut givens = Vec::new();
    for (row, line) in (0..).zip(lines) {
        givens.extend(parse_row(shape, row, line)?);
    }
    Board::new(shape, givens).map_err(PuzzleError::Board)
}

/// The givens in `line`, the text of row `row` of a board of `shape`.
fn parse_row(shape: Shape, row: u8, line: &str) -> Result<Vec<(Position, Digit)>, PuzzleError> {
    let side = usize::from(shape.side());
    let length = line.chars().count();
    if length != side {
        return Err(PuzzleError::RowLength {
            row: usize::from(row),
            expected: side,
            actual: length,
        });
    }
    let mut givens = Vec::new();
    for (col, symbol) in (0..).zip(line.chars()) {
        if symbol == EMPTY_MARKER {
            continue;
        }
        let digit = from_symbol(shape, symbol).map_err(|_| PuzzleError::InvalidSymbol {
            row,
            col,
            symbol,
        })?;
        let position = shape.position(row, col).map_err(PuzzleError::Shape)?;
        givens.push((position, digit));
    }
    Ok(givens)
}

/// Errors from parsing puzzle text. Rows and columns count from 0.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PuzzleError {
    /// The text has the wrong number of rows.
    RowCount {
        /// The side length of the board.
        expected: usize,
        /// The number of rows in the text.
        actual: usize,
    },
    /// A row has the wrong number of characters.
    RowLength {
        /// The row with the wrong length.
        row: usize,
        /// The side length of the board.
        expected: usize,
        /// The number of characters in the row.
        actual: usize,
    },
    /// A character is neither the empty marker nor a symbol for the board.
    InvalidSymbol {
        /// The row of the character.
        row: u8,
        /// The column of the character.
        col: u8,
        /// The character that was found.
        symbol: char,
    },
    /// A box shape or position is not allowed.
    Shape(ShapeError),
    /// The givens don't make a valid board.
    Board(BoardError),
}

impl fmt::Display for PuzzleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::RowCount { expected, actual } => {
                write!(f, "expected {expected} rows, found {actual}")
            }
            Self::RowLength {
                row,
                expected,
                actual,
            } => write!(f, "row {row} has {actual} characters, expected {expected}"),
            Self::InvalidSymbol { row, col, symbol } => write!(
                f,
                "row {row}, column {col}: {symbol:?} is neither {EMPTY_MARKER:?} \
                 nor a digit on this board"
            ),
            Self::Shape(error) => error.fmt(f),
            Self::Board(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for PuzzleError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::Cell;

    const WIDE: [&str; 6] = ["1.....", "......", "....5.", "......", "......", ".....6"];

    fn wide() -> Shape {
        Shape::new(2, 3).unwrap()
    }

    fn parse(rows: &[&str]) -> Result<Board, PuzzleError> {
        parse_puzzle(wide(), &rows.join("\n"))
    }

    /// The digit value of the given at `row`, `col`, or `None` if empty.
    fn given(board: &Board, row: u8, col: u8) -> Option<u8> {
        let position = board.shape().position(row, col).unwrap();
        match board.cell(position).unwrap() {
            Cell::Given(digit) => Some(digit.value()),
            Cell::Empty => None,
            Cell::Entered(_) => panic!("parsed puzzles have no entries"),
        }
    }

    fn filled(board: &Board) -> usize {
        board
            .shape()
            .positions()
            .filter(|&at| board.cell(at) != Ok(Cell::Empty))
            .count()
    }

    #[test]
    fn places_givens_by_row_and_column() {
        let board = parse(&WIDE).unwrap();
        assert_eq!(given(&board, 0, 0), Some(1));
        assert_eq!(given(&board, 2, 4), Some(5));
        assert_eq!(given(&board, 5, 5), Some(6));
        assert_eq!(filled(&board), 3);
    }

    #[test]
    fn accepts_puzzle_without_givens() {
        let board = parse(&["......"; 6]).unwrap();
        assert_eq!(filled(&board), 0);
    }

    #[test]
    fn ignores_indentation_and_blank_lines() {
        let indented =
            "\n\n    1.....\n    ......\n    ....5.  \n\n    ......\n    ......\n    .....6\n   \n";
        assert_eq!(parse_puzzle(wide(), indented), parse(&WIDE));
    }

    #[test]
    fn reads_hexadecimal_givens_in_either_case() {
        let shape = Shape::new(4, 4).unwrap();
        let mut rows = vec![".".repeat(16); 16];
        rows[0] = format!("0f{}", ".".repeat(14));
        rows[1] = format!("....A{}", ".".repeat(11));
        let board = parse_puzzle(shape, &rows.join("\n")).unwrap();
        assert_eq!(given(&board, 0, 0), Some(1));
        assert_eq!(given(&board, 0, 1), Some(16));
        assert_eq!(given(&board, 1, 4), Some(11));
    }

    #[test]
    fn rejects_too_few_rows() {
        assert_eq!(
            parse(&WIDE[..5]),
            Err(PuzzleError::RowCount {
                expected: 6,
                actual: 5
            })
        );
    }

    #[test]
    fn rejects_row_that_is_too_long() {
        let mut rows = WIDE;
        rows[2] = ".......";
        assert_eq!(
            parse(&rows),
            Err(PuzzleError::RowLength {
                row: 2,
                expected: 6,
                actual: 7
            })
        );
    }

    #[test]
    fn rejects_symbol_beyond_board_size() {
        let mut rows = WIDE;
        rows[1] = "....7.";
        assert_eq!(
            parse(&rows),
            Err(PuzzleError::InvalidSymbol {
                row: 1,
                col: 4,
                symbol: '7'
            })
        );
    }

    #[test]
    fn rejects_equal_givens_in_a_non_square_box() {
        let shape = wide();
        let mut rows = ["......"; 6];
        rows[0] = "1.....";
        rows[1] = "..1...";
        assert_eq!(
            parse(&rows),
            Err(PuzzleError::Board(BoardError::ConflictingGivens(vec![
                shape.position(0, 0).unwrap(),
                shape.position(1, 2).unwrap(),
            ])))
        );
    }
}
