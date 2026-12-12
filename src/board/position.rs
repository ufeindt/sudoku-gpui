//! Positions of cells on a board.

use super::{Shape, ShapeError};

/// The row and column of a cell, checked against the shape it was made for.
///
/// Rows and columns are numbered from 0, top to bottom and left to right.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Position {
    shape: Shape,
    row: u8,
    col: u8,
}

impl Shape {
    /// Creates the position at `row` and `col` on a board of this shape.
    ///
    /// # Errors
    ///
    /// Returns [`ShapeError::PositionOutOfRange`] if the row or column is
    /// not below [`Shape::side`].
    pub fn position(self, row: u8, col: u8) -> Result<Position, ShapeError> {
        if row < self.side() && col < self.side() {
            Ok(Position {
                shape: self,
                row,
                col,
            })
        } else {
            Err(ShapeError::PositionOutOfRange { row, col })
        }
    }
}

impl Shape {
    /// Every position on a board of this shape, in reading order: left to
    /// right, then top to bottom.
    pub fn positions(self) -> impl Iterator<Item = Position> {
        (0..self.side()).flat_map(move |row| {
            (0..self.side()).map(move |col| Position {
                shape: self,
                row,
                col,
            })
        })
    }
}

impl Position {
    /// The shape this position was made for.
    pub fn shape(self) -> Shape {
        self.shape
    }

    /// The row, counted from 0 at the top.
    pub fn row(self) -> u8 {
        self.row
    }

    /// The column, counted from 0 at the left.
    pub fn col(self) -> u8 {
        self.col
    }

    /// The index of this position in a row-major list of all cells.
    pub(crate) fn index(self) -> usize {
        usize::from(self.row) * usize::from(self.shape.side()) + usize::from(self.col)
    }

    /// The box this position lies in. Boxes are numbered from 0 in reading
    /// order: left to right, then top to bottom.
    pub fn box_index(self) -> u8 {
        let boxes_per_band = self.shape.side() / self.shape.box_cols();
        (self.row / self.shape.box_rows()) * boxes_per_band + self.col / self.shape.box_cols()
    }
}

#[cfg(test)]
mod tests {
    use crate::board::{Shape, ShapeError};

    #[test]
    fn accepts_last_cell_of_six_by_six_board() {
        let shape = Shape::new(2, 3).unwrap();
        let position = shape.position(5, 5).unwrap();
        assert_eq!((position.row(), position.col()), (5, 5));
        assert_eq!(position.shape(), shape);
    }

    #[test]
    fn rejects_row_outside_six_by_six_board() {
        let shape = Shape::new(2, 3).unwrap();
        assert_eq!(
            shape.position(6, 0),
            Err(ShapeError::PositionOutOfRange { row: 6, col: 0 })
        );
    }

    #[test]
    fn rejects_column_outside_six_by_six_board() {
        let shape = Shape::new(2, 3).unwrap();
        assert_eq!(
            shape.position(0, 6),
            Err(ShapeError::PositionOutOfRange { row: 0, col: 6 })
        );
    }

    fn box_of(shape: Shape, row: u8, col: u8) -> u8 {
        shape.position(row, col).unwrap().box_index()
    }

    #[test]
    fn numbers_two_by_three_boxes_in_reading_order() {
        let shape = Shape::new(2, 3).unwrap();
        assert_eq!(box_of(shape, 0, 0), 0);
        assert_eq!(box_of(shape, 0, 3), 1);
        assert_eq!(box_of(shape, 2, 0), 2);
        assert_eq!(box_of(shape, 5, 5), 5);
    }

    #[test]
    fn keeps_box_orientation_apart() {
        let wide = Shape::new(2, 3).unwrap();
        let tall = Shape::new(3, 2).unwrap();
        assert_ne!(wide, tall);
        assert_ne!(box_of(wide, 2, 0), box_of(wide, 0, 0));
        assert_eq!(box_of(tall, 2, 0), box_of(tall, 0, 0));
    }

    #[test]
    fn lists_all_positions_in_reading_order() {
        let shape = Shape::new(2, 3).unwrap();
        let positions: Vec<_> = shape.positions().collect();
        assert_eq!(positions.len(), shape.cell_count());
        assert_eq!(positions[0], shape.position(0, 0).unwrap());
        assert_eq!(positions[1], shape.position(0, 1).unwrap());
        assert_eq!(positions[6], shape.position(1, 0).unwrap());
        assert_eq!(positions[35], shape.position(5, 5).unwrap());
    }
}
