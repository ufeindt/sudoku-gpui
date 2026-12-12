//! Conversion between digits and the characters shown on screen.
//!
//! Boards with side length up to [`DECIMAL_SIDE_LIMIT`] show digit `d` as the
//! decimal character for `d`. Larger boards count from `0`: digit 1 is `0`,
//! digit 10 is `9`, digit 11 is `A`, and so on up to `Z`.

use std::fmt;

use crate::board::{Digit, Shape};

/// The largest side length whose digits are shown as `1` to the side length.
pub const DECIMAL_SIDE_LIMIT: u8 = 9;

/// The number of distinct symbols: `0`–`9` and `A`–`Z`.
const SYMBOL_RADIX: u32 = 36;

/// Returns the character shown on screen for `digit`, based on the side
/// length of the digit's shape.
pub fn to_symbol(digit: Digit) -> char {
    let value = u32::from(digit.value());
    let symbol_value = if digit.shape().side() > DECIMAL_SIDE_LIMIT {
        value - 1
    } else {
        value
    };
    // Cannot fail: a digit is at most the largest side length, 36. Boards
    // that large take one off, so `symbol_value` is always below
    // `SYMBOL_RADIX` and has a symbol.
    char::from_digit(symbol_value, SYMBOL_RADIX)
        .expect("every digit value is below the symbol radix")
        .to_ascii_uppercase()
}

/// Returns the digit shown as `symbol` on a board of `shape`. Letters are
/// accepted in either case.
///
/// # Errors
///
/// Returns [`SymbolError::NotASymbol`] if `symbol` does not stand for a
/// digit on a board of this shape.
pub fn from_symbol(shape: Shape, symbol: char) -> Result<Digit, SymbolError> {
    let not_a_symbol = SymbolError::NotASymbol {
        symbol,
        side: shape.side(),
    };
    let symbol_value = symbol.to_digit(SYMBOL_RADIX).ok_or(not_a_symbol.clone())?;
    let value = if shape.side() > DECIMAL_SIDE_LIMIT {
        symbol_value + 1
    } else {
        symbol_value
    };
    u8::try_from(value)
        .ok()
        .and_then(|value| shape.digit(value).ok())
        .ok_or(not_a_symbol)
}

/// Errors from parsing symbols into digits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SymbolError {
    /// The character does not stand for a digit on a board of this size.
    NotASymbol {
        /// The character that was parsed.
        symbol: char,
        /// The side length of the board.
        side: u8,
    },
}

impl fmt::Display for SymbolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotASymbol { symbol, side } => {
                write!(f, "{symbol:?} is not a digit on a {side}×{side} board")
            }
        }
    }
}

impl std::error::Error for SymbolError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::board::{MAX_BOX_DIMENSION, MIN_BOX_DIMENSION, Shape};

    fn symbol(box_rows: u8, box_cols: u8, value: u8) -> char {
        let shape = Shape::new(box_rows, box_cols).unwrap();
        to_symbol(shape.digit(value).unwrap())
    }

    #[test]
    fn six_by_six_board_uses_one_to_six() {
        assert_eq!(symbol(2, 3, 1), '1');
        assert_eq!(symbol(2, 3, 6), '6');
    }

    #[test]
    fn nine_by_nine_board_uses_one_to_nine() {
        assert_eq!(symbol(3, 3, 9), '9');
    }

    #[test]
    fn twelve_by_twelve_board_starts_at_zero_and_uses_letters() {
        assert_eq!(symbol(3, 4, 1), '0');
        assert_eq!(symbol(3, 4, 10), '9');
        assert_eq!(symbol(3, 4, 11), 'A');
        assert_eq!(symbol(3, 4, 12), 'B');
    }

    #[test]
    fn sixteen_by_sixteen_board_is_hexadecimal() {
        assert_eq!(symbol(4, 4, 1), '0');
        assert_eq!(symbol(4, 4, 16), 'F');
    }

    #[test]
    fn thirty_six_by_thirty_six_board_ends_at_z() {
        assert_eq!(symbol(6, 6, 36), 'Z');
    }

    fn all_shapes() -> impl Iterator<Item = Shape> {
        let dimensions = MIN_BOX_DIMENSION..=MAX_BOX_DIMENSION;
        dimensions.clone().flat_map(move |box_rows| {
            dimensions
                .clone()
                .map(move |box_cols| Shape::new(box_rows, box_cols).unwrap())
        })
    }

    fn assert_not_a_symbol(shape: Shape, symbol: char) {
        assert_eq!(
            from_symbol(shape, symbol),
            Err(SymbolError::NotASymbol {
                symbol,
                side: shape.side()
            })
        );
    }

    #[test]
    fn every_digit_of_every_shape_round_trips() {
        let shapes: Vec<Shape> = all_shapes().collect();
        assert_eq!(shapes.len(), 25);
        for shape in shapes {
            for value in 1..=shape.side() {
                let digit = shape.digit(value).unwrap();
                assert_eq!(from_symbol(shape, to_symbol(digit)), Ok(digit));
            }
        }
    }

    #[test]
    fn parses_lowercase_letters() {
        let shape = Shape::new(4, 4).unwrap();
        assert_eq!(from_symbol(shape, 'f'), Ok(shape.digit(16).unwrap()));
    }

    #[test]
    fn rejects_zero_on_nine_by_nine_board() {
        assert_not_a_symbol(Shape::new(3, 3).unwrap(), '0');
    }

    #[test]
    fn rejects_symbols_beyond_board_size() {
        assert_not_a_symbol(Shape::new(4, 4).unwrap(), 'G');
        assert_not_a_symbol(Shape::new(2, 3).unwrap(), '7');
    }

    #[test]
    fn rejects_characters_that_are_no_symbol() {
        for shape in all_shapes() {
            assert_not_a_symbol(shape, '.');
            assert_not_a_symbol(shape, ' ');
        }
    }
}
