//! Rectangular topology over two-coordinate Squarebit cells.

use crate::DimBit;
use std::array;
use std::error::Error;
use std::fmt;
use std::ops::{BitAnd, BitOr, BitXor, Not};

/// Rectangular grid of `W * H` Squarebit cells.
///
/// Cells are indexed `[row][column]`. X and Y remain local state coordinates,
/// not spatial axes.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SquareGrid<const W: usize, const H: usize> {
    cells: [[DimBit<2>; W]; H],
}

/// Four Squarebits arranged as a 2-by-2, eight-bit-capacity grid.
pub type SquareByte = SquareGrid<2, 2>;

impl<const W: usize, const H: usize> SquareGrid<W, H> {
    /// Constructs a rectangular grid from row-major cells.
    ///
    /// # Errors
    ///
    /// Returns an error when width or height is zero.
    pub const fn new(cells: [[DimBit<2>; W]; H]) -> Result<Self, SquareGridError> {
        if W == 0 || H == 0 {
            Err(SquareGridError::UnsupportedDimensions {
                width: W,
                height: H,
            })
        } else {
            Ok(Self { cells })
        }
    }

    /// Constructs a grid from independent X and Y Boolean planes.
    ///
    /// # Errors
    ///
    /// Returns an error when width or height is zero.
    pub fn from_planes(x: [[bool; W]; H], y: [[bool; W]; H]) -> Result<Self, SquareGridError> {
        let cells = array::from_fn(|row| {
            array::from_fn(|column| {
                DimBit::from_validated_value(
                    u128::from(x[row][column]) | (u128::from(y[row][column]) << 1),
                )
            })
        });
        Self::new(cells)
    }

    /// Returns `(width,height)`.
    #[must_use]
    pub const fn dimensions(&self) -> (usize, usize) {
        (W, H)
    }

    /// Returns the exact information capacity `2 * W * H` in bits.
    #[must_use]
    pub const fn capacity_bits(&self) -> usize {
        2 * W * H
    }

    /// Returns one cell.
    ///
    /// # Errors
    ///
    /// Returns an error when row or column is outside the grid.
    pub fn cell(&self, row: usize, column: usize) -> Result<DimBit<2>, SquareGridError> {
        if row >= H || column >= W {
            Err(SquareGridError::CellOutOfRange {
                row,
                column,
                width: W,
                height: H,
            })
        } else {
            Ok(self.cells[row][column])
        }
    }

    /// Returns a copy with one cell replaced.
    ///
    /// # Errors
    ///
    /// Returns an error when row or column is outside the grid.
    pub fn with_cell(
        self,
        row: usize,
        column: usize,
        value: DimBit<2>,
    ) -> Result<Self, SquareGridError> {
        if row >= H || column >= W {
            return Err(SquareGridError::CellOutOfRange {
                row,
                column,
                width: W,
                height: H,
            });
        }
        let mut result = self;
        result.cells[row][column] = value;
        Ok(result)
    }

    /// Returns the X Boolean plane.
    #[must_use]
    pub fn x_plane(&self) -> [[bool; W]; H] {
        array::from_fn(|row| array::from_fn(|column| self.cells[row][column].value() & 1 != 0))
    }

    /// Returns the Y Boolean plane.
    #[must_use]
    pub fn y_plane(&self) -> [[bool; W]; H] {
        array::from_fn(|row| array::from_fn(|column| self.cells[row][column].value() & 2 != 0))
    }

    /// Serializes cells in row-major order.
    #[must_use]
    pub fn row_major(&self) -> Vec<DimBit<2>> {
        self.cells.iter().flatten().copied().collect()
    }

    /// Serializes cells in column-major order.
    #[must_use]
    pub fn column_major(&self) -> Vec<DimBit<2>> {
        let mut values = Vec::with_capacity(W * H);
        for column in 0..W {
            for row in 0..H {
                values.push(self.cells[row][column]);
            }
        }
        values
    }

    /// Transposes cell locations without changing local cell states.
    #[must_use]
    pub fn transpose(self) -> SquareGrid<H, W> {
        SquareGrid::from_validated(array::from_fn(|row| {
            array::from_fn(|column| self.cells[column][row])
        }))
    }

    /// Reflects the grid by reversing row order.
    #[must_use]
    pub fn reflect_rows(self) -> Self {
        Self::from_validated(array::from_fn(|row| self.cells[H - 1 - row]))
    }

    /// Reflects the grid by reversing column order.
    #[must_use]
    pub fn reflect_columns(self) -> Self {
        Self::from_validated(array::from_fn(|row| {
            array::from_fn(|column| self.cells[row][W - 1 - column])
        }))
    }

    /// Rotates cell locations clockwise; local states are unchanged.
    #[must_use]
    pub fn rotate_grid_right(self) -> SquareGrid<H, W> {
        SquareGrid::from_validated(array::from_fn(|row| {
            array::from_fn(|column| self.cells[H - 1 - column][row])
        }))
    }

    /// Rotates cell locations counterclockwise; local states are unchanged.
    #[must_use]
    pub fn rotate_grid_left(self) -> SquareGrid<H, W> {
        SquareGrid::from_validated(array::from_fn(|row| {
            array::from_fn(|column| self.cells[column][W - 1 - row])
        }))
    }

    /// Rotates every local Squarebit clockwise without moving cells.
    #[must_use]
    pub fn rotate_cells_right(self) -> Self {
        Self::from_validated(array::from_fn(|row| {
            array::from_fn(|column| self.cells[row][column].rotate_right())
        }))
    }

    /// Rotates both the grid locations and every local cell clockwise.
    #[must_use]
    pub fn rotate_both_right(self) -> SquareGrid<H, W> {
        self.rotate_cells_right().rotate_grid_right()
    }

    const fn from_validated(cells: [[DimBit<2>; W]; H]) -> Self {
        Self { cells }
    }
}

impl<const W: usize, const H: usize> BitAnd for SquareGrid<W, H> {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        Self::from_validated(array::from_fn(|row| {
            array::from_fn(|column| self.cells[row][column] & rhs.cells[row][column])
        }))
    }
}

impl<const W: usize, const H: usize> BitOr for SquareGrid<W, H> {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self::from_validated(array::from_fn(|row| {
            array::from_fn(|column| self.cells[row][column] | rhs.cells[row][column])
        }))
    }
}

impl<const W: usize, const H: usize> BitXor for SquareGrid<W, H> {
    type Output = Self;

    fn bitxor(self, rhs: Self) -> Self::Output {
        Self::from_validated(array::from_fn(|row| {
            array::from_fn(|column| self.cells[row][column] ^ rhs.cells[row][column])
        }))
    }
}

impl<const W: usize, const H: usize> Not for SquareGrid<W, H> {
    type Output = Self;

    fn not(self) -> Self::Output {
        Self::from_validated(array::from_fn(|row| {
            array::from_fn(|column| !self.cells[row][column])
        }))
    }
}

/// Invalid `SquareGrid` dimensions or cell address.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SquareGridError {
    /// Width and height must both be positive.
    UnsupportedDimensions { width: usize, height: usize },
    /// A requested cell lies outside the rectangular bounds.
    CellOutOfRange {
        row: usize,
        column: usize,
        width: usize,
        height: usize,
    },
}

impl fmt::Display for SquareGridError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::UnsupportedDimensions { width, height } => write!(
                formatter,
                "SquareGrid dimensions must be positive; received {width}x{height}"
            ),
            Self::CellOutOfRange {
                row,
                column,
                width,
                height,
            } => write!(
                formatter,
                "cell ({row},{column}) is outside SquareGrid<{width},{height}>"
            ),
        }
    }
}

impl Error for SquareGridError {}
