//! Board shapes defined by their box dimensions.

use std::fmt;

/// The smallest allowed box height or width.
pub const MIN_BOX_DIMENSION: u8 = 2;
/// The largest allowed box height or width.
pub const MAX_BOX_DIMENSION: u8 = 6;

/// The shape of a board, defined by the height and width of its boxes.
///
/// A board with `box_rows × box_cols` boxes has side length
/// `box_rows * box_cols`. Box height and width are kept apart, so 2×3 and
/// 3×2 boxes are different shapes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Shape {
    box_rows: u8,
    box_cols: u8,
}

impl Shape {
    /// Creates a shape with boxes `box_rows` high and `box_cols` wide.
    ///
    /// # Errors
    ///
    /// Returns [`ShapeError::BoxDimensionOutOfRange`] unless both dimensions
    /// are between [`MIN_BOX_DIMENSION`] and [`MAX_BOX_DIMENSION`].
    pub fn new(box_rows: u8, box_cols: u8) -> Result<Self, ShapeError> {
        let allowed = MIN_BOX_DIMENSION..=MAX_BOX_DIMENSION;
        if allowed.contains(&box_rows) && allowed.contains(&box_cols) {
            Ok(Self { box_rows, box_cols })
        } else {
            Err(ShapeError::BoxDimensionOutOfRange { box_rows, box_cols })
        }
    }

    /// The height of each box, in cells.
    pub fn box_rows(self) -> u8 {
        self.box_rows
    }

    /// The width of each box, in cells.
    pub fn box_cols(self) -> u8 {
        self.box_cols
    }

    /// The number of cells along each side of the board, which is also the
    /// highest digit.
    pub fn side(self) -> u8 {
        self.box_rows * self.box_cols
    }

    /// The total number of cells on the board.
    pub fn cell_count(self) -> usize {
        usize::from(self.side()) * usize::from(self.side())
    }
}

/// Errors from creating shapes, or positions and digits for a shape.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShapeError {
    /// A box dimension is outside the allowed range.
    BoxDimensionOutOfRange {
        /// The requested box height.
        box_rows: u8,
        /// The requested box width.
        box_cols: u8,
    },
    /// A position lies outside the board.
    PositionOutOfRange {
        /// The requested row.
        row: u8,
        /// The requested column.
        col: u8,
    },
    /// A digit is outside `1..=side`.
    DigitOutOfRange {
        /// The requested value.
        value: u8,
    },
}

impl fmt::Display for ShapeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BoxDimensionOutOfRange { box_rows, box_cols } => write!(
                f,
                "box shape {box_rows}×{box_cols} is not allowed: each dimension \
                 must be between {MIN_BOX_DIMENSION} and {MAX_BOX_DIMENSION}"
            ),
            Self::PositionOutOfRange { row, col } => {
                write!(f, "row {row}, column {col} is outside the board")
            }
            Self::DigitOutOfRange { value } => {
                write!(f, "{value} is not a digit on this board")
            }
        }
    }
}

impl std::error::Error for ShapeError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn square_boxes_of_three_give_side_nine() {
        let shape = Shape::new(3, 3).unwrap();
        assert_eq!(shape.side(), 9);
        assert_eq!(shape.cell_count(), 81);
    }

    #[test]
    fn two_by_three_boxes_give_side_six() {
        let shape = Shape::new(2, 3).unwrap();
        assert_eq!(shape.side(), 6);
        assert_eq!(shape.box_rows(), 2);
        assert_eq!(shape.box_cols(), 3);
        assert_eq!(shape.cell_count(), 36);
    }

    #[test]
    fn smallest_and_largest_shapes() {
        assert_eq!(Shape::new(2, 2).unwrap().side(), 4);
        assert_eq!(Shape::new(6, 6).unwrap().side(), 36);
    }

    #[test]
    fn rejects_box_dimension_of_one() {
        assert_eq!(
            Shape::new(1, 3),
            Err(ShapeError::BoxDimensionOutOfRange {
                box_rows: 1,
                box_cols: 3
            })
        );
        assert_eq!(
            Shape::new(3, 1),
            Err(ShapeError::BoxDimensionOutOfRange {
                box_rows: 3,
                box_cols: 1
            })
        );
    }

    #[test]
    fn rejects_box_dimension_of_seven() {
        assert_eq!(
            Shape::new(7, 2),
            Err(ShapeError::BoxDimensionOutOfRange {
                box_rows: 7,
                box_cols: 2
            })
        );
        assert_eq!(
            Shape::new(2, 7),
            Err(ShapeError::BoxDimensionOutOfRange {
                box_rows: 2,
                box_cols: 7
            })
        );
    }
}
