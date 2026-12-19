//! Digits that can be placed on a board.

use super::{Shape, ShapeError};

/// A digit from 1 to the side length of the shape it was made for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Digit {
    shape: Shape,
    value: u8,
}

impl Shape {
    /// Creates the digit `value` for a board of this shape.
    ///
    /// # Errors
    ///
    /// Returns [`ShapeError::DigitOutOfRange`] unless `value` is between 1
    /// and [`Shape::side`].
    pub fn digit(self, value: u8) -> Result<Digit, ShapeError> {
        if (1..=self.side()).contains(&value) {
            Ok(Digit { shape: self, value })
        } else {
            Err(ShapeError::DigitOutOfRange { value })
        }
    }
}

impl Digit {
    /// The shape this digit was made for.
    pub fn shape(self) -> Shape {
        self.shape
    }

    /// The digit's value, from 1 to the side length.
    pub fn value(self) -> u8 {
        self.value
    }
}

#[cfg(test)]
mod tests {
    use crate::board::{Shape, ShapeError};

    #[test]
    fn accepts_highest_digit_of_six_by_six_board() {
        let shape = Shape::new(2, 3).unwrap();
        let digit = shape.digit(6).unwrap();
        assert_eq!(digit.value(), 6);
        assert_eq!(digit.shape(), shape);
    }

    #[test]
    fn rejects_digit_above_side() {
        let shape = Shape::new(2, 3).unwrap();
        assert_eq!(
            shape.digit(7),
            Err(ShapeError::DigitOutOfRange { value: 7 })
        );
    }

    #[test]
    fn rejects_zero() {
        let shape = Shape::new(2, 3).unwrap();
        assert_eq!(
            shape.digit(0),
            Err(ShapeError::DigitOutOfRange { value: 0 })
        );
    }
}
