//! Four-element-field scalars and matrices backed by Squarebit coordinates.

use crate::{DimBit, SquareGrid, SquareGridError};
use std::array;
use std::error::Error;
use std::fmt;
use std::ops::{Add, Mul, Sub};

/// An element `a + b*alpha` of `GF(4)`, where `alpha^2 = alpha + 1`.
///
/// Packed bit zero is the constant coefficient `a` (Squarebit X); bit one is
/// the alpha coefficient `b` (Squarebit Y).
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Gf4(u8);

impl Gf4 {
    /// Additive identity.
    pub const ZERO: Self = Self(0);
    /// Multiplicative identity.
    pub const ONE: Self = Self(1);
    /// Polynomial-basis element `alpha`.
    pub const ALPHA: Self = Self(2);
    /// Polynomial-basis element `alpha + 1`.
    pub const ALPHA_PLUS_ONE: Self = Self(3);

    /// All field elements in packed order.
    pub const ELEMENTS: [Self; 4] = [Self::ZERO, Self::ONE, Self::ALPHA, Self::ALPHA_PLUS_ONE];

    /// Constructs a field element from its packed two-bit representation.
    ///
    /// # Errors
    ///
    /// Returns an error when `value` is greater than three.
    pub const fn new(value: u8) -> Result<Self, Gf4Error> {
        if value <= 3 {
            Ok(Self(value))
        } else {
            Err(Gf4Error::ValueOutOfRange { value })
        }
    }

    /// Returns the packed two-bit representation.
    #[must_use]
    pub const fn value(self) -> u8 {
        self.0
    }

    /// Returns `(constant coefficient, alpha coefficient)`.
    #[must_use]
    pub const fn coefficients(self) -> (bool, bool) {
        (self.0 & 1 != 0, self.0 & 2 != 0)
    }

    const fn polynomial_sum(self, rhs: Self) -> Self {
        Self(self.0 ^ rhs.0)
    }

    /// Raises this value to a nonnegative integer power.
    #[must_use]
    pub fn pow(self, mut exponent: u32) -> Self {
        let mut base = self;
        let mut result = Self::ONE;
        while exponent != 0 {
            if exponent & 1 != 0 {
                result = result * base;
            }
            base = base * base;
            exponent >>= 1;
        }
        result
    }

    /// Returns the multiplicative inverse, or `None` for zero.
    #[must_use]
    pub const fn inverse(self) -> Option<Self> {
        match self.0 {
            0 => None,
            1 => Some(Self::ONE),
            2 => Some(Self::ALPHA_PLUS_ONE),
            3 => Some(Self::ALPHA),
            _ => unreachable!(),
        }
    }

    /// Divides by a nonzero field element.
    ///
    /// # Errors
    ///
    /// Returns [`Gf4Error::DivisionByZero`] when `rhs` is zero.
    pub fn divide(self, rhs: Self) -> Result<Self, Gf4Error> {
        rhs.inverse()
            .map(|inverse| self * inverse)
            .ok_or(Gf4Error::DivisionByZero)
    }
}

impl From<DimBit<2>> for Gf4 {
    fn from(value: DimBit<2>) -> Self {
        let coordinates = value.coordinates();
        Self(u8::from(coordinates[0]) | (u8::from(coordinates[1]) << 1))
    }
}

impl From<Gf4> for DimBit<2> {
    fn from(value: Gf4) -> Self {
        Self::from_validated_value(value.0.into())
    }
}

impl Add for Gf4 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        self.polynomial_sum(rhs)
    }
}

impl Sub for Gf4 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        self.polynomial_sum(rhs)
    }
}

impl Mul for Gf4 {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self::Output {
        let (a, b) = self.coefficients();
        let (c, d) = rhs.coefficients();
        let constant = (a & c) ^ (b & d);
        let alpha = (a & d) ^ (b & c) ^ (b & d);
        Self(u8::from(constant) | (u8::from(alpha) << 1))
    }
}

impl fmt::Display for Gf4 {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            0 => formatter.write_str("0"),
            1 => formatter.write_str("1"),
            2 => formatter.write_str("alpha"),
            3 => formatter.write_str("alpha+1"),
            _ => unreachable!(),
        }
    }
}

/// An `R`-row, `C`-column matrix over `GF(4)`.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct Gf4Matrix<const C: usize, const R: usize> {
    entries: [[Gf4; C]; R],
}

impl<const C: usize, const R: usize> Gf4Matrix<C, R> {
    /// Constructs a matrix from rows.
    ///
    /// # Errors
    ///
    /// Returns an error when either matrix dimension is zero.
    pub const fn new(entries: [[Gf4; C]; R]) -> Result<Self, Gf4MatrixError> {
        if C == 0 || R == 0 {
            Err(Gf4MatrixError::UnsupportedDimensions {
                columns: C,
                rows: R,
            })
        } else {
            Ok(Self { entries })
        }
    }

    /// Returns `(columns,rows)`.
    #[must_use]
    pub const fn dimensions(&self) -> (usize, usize) {
        (C, R)
    }

    /// Returns all entries in row-major nested-array form.
    #[must_use]
    pub const fn entries(&self) -> &[[Gf4; C]; R] {
        &self.entries
    }

    /// Returns one entry.
    ///
    /// # Errors
    ///
    /// Returns an error when `(row,column)` lies outside the matrix.
    pub fn entry(&self, row: usize, column: usize) -> Result<Gf4, Gf4MatrixError> {
        if row >= R || column >= C {
            Err(Gf4MatrixError::EntryOutOfRange {
                row,
                column,
                columns: C,
                rows: R,
            })
        } else {
            Ok(self.entries[row][column])
        }
    }

    /// Returns a copy with one entry replaced.
    ///
    /// # Errors
    ///
    /// Returns an error when `(row,column)` lies outside the matrix.
    pub fn with_entry(self, row: usize, column: usize, value: Gf4) -> Result<Self, Gf4MatrixError> {
        if row >= R || column >= C {
            return Err(Gf4MatrixError::EntryOutOfRange {
                row,
                column,
                columns: C,
                rows: R,
            });
        }
        let mut result = self;
        result.entries[row][column] = value;
        Ok(result)
    }

    /// Transposes the matrix.
    #[must_use]
    pub fn transpose(self) -> Gf4Matrix<R, C> {
        Gf4Matrix::from_validated(array::from_fn(|row| {
            array::from_fn(|column| self.entries[column][row])
        }))
    }

    /// Multiplies this `R x C` matrix by a `C x K` matrix.
    #[must_use]
    pub fn multiply<const K: usize>(&self, rhs: &Gf4Matrix<K, C>) -> Gf4Matrix<K, R> {
        Gf4Matrix::from_validated(array::from_fn(|row| {
            array::from_fn(|column| {
                (0..C).fold(Gf4::ZERO, |sum, inner| {
                    sum + self.entries[row][inner] * rhs.entries[inner][column]
                })
            })
        }))
    }

    /// Multiplies this matrix by a column vector of length `C`.
    #[must_use]
    pub fn multiply_vector(&self, rhs: [Gf4; C]) -> [Gf4; R] {
        array::from_fn(|row| {
            (0..C).fold(Gf4::ZERO, |sum, column| {
                sum + self.entries[row][column] * rhs[column]
            })
        })
    }

    /// Converts the field entries to a cell-for-cell `SquareGrid`.
    ///
    /// # Errors
    ///
    /// Returns an error only if a zero-sized matrix type is somehow supplied.
    pub fn to_square_grid(self) -> Result<SquareGrid<C, R>, SquareGridError> {
        SquareGrid::new(array::from_fn(|row| {
            array::from_fn(|column| self.entries[row][column].into())
        }))
    }

    /// Reinterprets a `SquareGrid` cell-for-cell as a field matrix.
    #[must_use]
    pub fn from_square_grid(grid: SquareGrid<C, R>) -> Self {
        let x = grid.x_plane();
        let y = grid.y_plane();
        Self::from_validated(array::from_fn(|row| {
            array::from_fn(|column| Gf4(u8::from(x[row][column]) | (u8::from(y[row][column]) << 1)))
        }))
    }

    pub(crate) const fn from_validated(entries: [[Gf4; C]; R]) -> Self {
        Self { entries }
    }
}

impl<const N: usize> Gf4Matrix<N, N> {
    /// Returns the `N x N` identity matrix.
    ///
    /// # Errors
    ///
    /// Returns an error when `N` is zero.
    pub fn identity() -> Result<Self, Gf4MatrixError> {
        Self::new(array::from_fn(|row| {
            array::from_fn(|column| if row == column { Gf4::ONE } else { Gf4::ZERO })
        }))
    }
}

impl<const C: usize, const R: usize> Add for Gf4Matrix<C, R> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self::from_validated(array::from_fn(|row| {
            array::from_fn(|column| self.entries[row][column] + rhs.entries[row][column])
        }))
    }
}

/// Invalid field value or scalar operation.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Gf4Error {
    /// A packed input used bits outside the field representation.
    ValueOutOfRange { value: u8 },
    /// Division by the additive identity is undefined.
    DivisionByZero,
}

impl fmt::Display for Gf4Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::ValueOutOfRange { value } => {
                write!(formatter, "value {value} does not fit in GF(4)")
            }
            Self::DivisionByZero => formatter.write_str("division by zero in GF(4)"),
        }
    }
}

impl Error for Gf4Error {}

/// Invalid matrix dimensions or address.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Gf4MatrixError {
    /// Row and column counts must both be positive.
    UnsupportedDimensions { columns: usize, rows: usize },
    /// A requested entry lies outside the matrix bounds.
    EntryOutOfRange {
        row: usize,
        column: usize,
        columns: usize,
        rows: usize,
    },
}

impl fmt::Display for Gf4MatrixError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::UnsupportedDimensions { columns, rows } => write!(
                formatter,
                "GF(4) matrix dimensions must be positive; received {rows}x{columns}"
            ),
            Self::EntryOutOfRange {
                row,
                column,
                columns,
                rows,
            } => write!(
                formatter,
                "entry ({row},{column}) is outside GF(4) matrix {rows}x{columns}"
            ),
        }
    }
}

impl Error for Gf4MatrixError {}
