//! Reference model for Dimensional Bit Computing.
//!
//! [`DimBit<N>`] is a vertex of the Boolean hypercube `B^N`. Coordinate zero
//! is the least-significant coordinate, so `(x, y, z)` has the integer value
//! `x + 2y + 4z`.

use std::array;
use std::error::Error;
use std::fmt;
use std::ops::{BitAnd, BitOr, BitXor, Not};

/// Maximum dimensionality represented by the reference value type.
pub const MAX_DIMENSIONS: usize = u128::BITS as usize;

/// Maximum dimension for materializing a complete Gray cycle.
pub const MAX_ENUMERATED_DIMENSIONS: usize = 20;

/// A validated vertex of the Boolean hypercube `B^N`.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct DimBit<const N: usize> {
    value: u128,
}

impl<const N: usize> DimBit<N> {
    /// Constructs a value from its packed integer representation.
    ///
    /// # Errors
    ///
    /// Returns an error when `N` is unsupported or `value` does not fit in
    /// `N` coordinates.
    pub fn new(value: u128) -> Result<Self, DimBitError> {
        validate_dimensions::<N>()?;
        if value & !mask::<N>() != 0 {
            return Err(DimBitError::ValueOutOfRange {
                value,
                dimensions: N,
            });
        }
        Ok(Self { value })
    }

    /// Constructs a value from coordinates ordered `(x, y, z, ...)`.
    ///
    /// # Errors
    ///
    /// Returns an error when `N` is unsupported.
    pub fn from_coordinates(coordinates: [bool; N]) -> Result<Self, DimBitError> {
        validate_dimensions::<N>()?;
        let value = coordinates
            .into_iter()
            .enumerate()
            .fold(0_u128, |packed, (axis, bit)| {
                packed | (u128::from(bit) << axis)
            });
        Ok(Self { value })
    }

    /// Returns the packed integer representation.
    #[must_use]
    pub const fn value(self) -> u128 {
        self.value
    }

    /// Returns the number of state dimensions.
    #[must_use]
    pub const fn dimensions(self) -> usize {
        N
    }

    /// Returns coordinates ordered `(x, y, z, ...)`.
    #[must_use]
    pub fn coordinates(self) -> [bool; N] {
        array::from_fn(|axis| self.value & (1_u128 << axis) != 0)
    }

    /// Reads one coordinate.
    ///
    /// # Errors
    ///
    /// Returns an error when `axis` is outside `0..N`.
    pub fn coordinate(self, axis: usize) -> Result<bool, DimBitError> {
        validate_axis::<N>(axis)?;
        Ok(self.value & (1_u128 << axis) != 0)
    }

    /// Complements one coordinate.
    ///
    /// # Errors
    ///
    /// Returns an error when `axis` is outside `0..N`.
    pub fn flip(self, axis: usize) -> Result<Self, DimBitError> {
        validate_axis::<N>(axis)?;
        Ok(Self {
            value: self.value ^ (1_u128 << axis),
        })
    }

    /// Reorders every coordinate according to `axes`.
    ///
    /// Output coordinate `i` receives input coordinate `axes[i]`.
    ///
    /// # Errors
    ///
    /// Returns an error unless `axes` is a permutation of `0..N`.
    pub fn permute(self, axes: [usize; N]) -> Result<Self, DimBitError> {
        let mut seen = [false; N];
        for &axis in &axes {
            validate_axis::<N>(axis)?;
            if seen[axis] {
                return Err(DimBitError::InvalidPermutation);
            }
            seen[axis] = true;
        }

        let mut value = 0_u128;
        for (output, input) in axes.into_iter().enumerate() {
            if self.value & (1_u128 << input) != 0 {
                value |= 1_u128 << output;
            }
        }
        Ok(Self { value })
    }

    /// Exchanges two coordinates.
    ///
    /// # Errors
    ///
    /// Returns an error when either axis is outside `0..N`.
    pub fn swap(self, first: usize, second: usize) -> Result<Self, DimBitError> {
        validate_axis::<N>(first)?;
        validate_axis::<N>(second)?;
        let mut axes = array::from_fn(|axis| axis);
        axes.swap(first, second);
        self.permute(axes)
    }

    /// Flips `target` exactly when `control` is one.
    ///
    /// # Errors
    ///
    /// Returns an error for invalid axes or when control equals target.
    pub fn controlled_flip(self, control: usize, target: usize) -> Result<Self, DimBitError> {
        validate_axis::<N>(control)?;
        validate_axis::<N>(target)?;
        if control == target {
            return Err(DimBitError::ControlEqualsTarget { axis: control });
        }
        if self.coordinate(control)? {
            self.flip(target)
        } else {
            Ok(self)
        }
    }

    /// Returns the Hamming distance to another value of the same dimension.
    #[must_use]
    pub const fn hamming_distance(self, other: Self) -> u32 {
        (self.value ^ other.value).count_ones()
    }
}

impl DimBit<2> {
    /// Rotates a Squarebit clockwise by one quarter turn.
    #[must_use]
    pub const fn rotate_right(self) -> Self {
        let x = self.value & 1;
        let y = (self.value >> 1) & 1;
        Self {
            value: y | ((x ^ 1) << 1),
        }
    }

    /// Rotates a Squarebit counterclockwise by one quarter turn.
    #[must_use]
    pub const fn rotate_left(self) -> Self {
        let x = self.value & 1;
        let y = (self.value >> 1) & 1;
        Self {
            value: (y ^ 1) | (x << 1),
        }
    }
}

impl<const N: usize> BitAnd for DimBit<N> {
    type Output = Self;

    fn bitand(self, rhs: Self) -> Self::Output {
        Self {
            value: self.value & rhs.value,
        }
    }
}

impl<const N: usize> BitOr for DimBit<N> {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        Self {
            value: self.value | rhs.value,
        }
    }
}

impl<const N: usize> BitXor for DimBit<N> {
    type Output = Self;

    fn bitxor(self, rhs: Self) -> Self::Output {
        Self {
            value: self.value ^ rhs.value,
        }
    }
}

impl<const N: usize> Not for DimBit<N> {
    type Output = Self;

    fn not(self) -> Self::Output {
        Self {
            value: !self.value & mask::<N>(),
        }
    }
}

impl<const N: usize> fmt::Display for DimBit<N> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for axis in 0..N {
            let coordinate = u8::from(self.value & (1_u128 << axis) != 0);
            write!(formatter, "{coordinate}")?;
        }
        Ok(())
    }
}

/// Materializes the reflected Gray cycle for `B^N`.
///
/// Consecutive values, including the final and first values, differ on exactly
/// one coordinate.
///
/// # Errors
///
/// Returns an error when `N` is unsupported or too large to enumerate safely.
pub fn gray_cycle<const N: usize>() -> Result<Vec<DimBit<N>>, DimBitError> {
    validate_dimensions::<N>()?;
    if N > MAX_ENUMERATED_DIMENSIONS {
        return Err(DimBitError::EnumerationTooLarge {
            dimensions: N,
            maximum: MAX_ENUMERATED_DIMENSIONS,
        });
    }
    let count = 1_usize << N;
    (0..count)
        .map(|value| {
            let gray = value ^ (value >> 1);
            DimBit::new(gray as u128)
        })
        .collect()
}

const fn mask<const N: usize>() -> u128 {
    if N == MAX_DIMENSIONS {
        u128::MAX
    } else if N == 0 || N > MAX_DIMENSIONS {
        0
    } else {
        (1_u128 << N) - 1
    }
}

fn validate_dimensions<const N: usize>() -> Result<(), DimBitError> {
    if N == 0 || N > MAX_DIMENSIONS {
        Err(DimBitError::UnsupportedDimensions {
            dimensions: N,
            maximum: MAX_DIMENSIONS,
        })
    } else {
        Ok(())
    }
}

fn validate_axis<const N: usize>(axis: usize) -> Result<(), DimBitError> {
    validate_dimensions::<N>()?;
    if axis >= N {
        Err(DimBitError::AxisOutOfRange {
            axis,
            dimensions: N,
        })
    } else {
        Ok(())
    }
}

/// Validation failures for dimensional-bit values and gates.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DimBitError {
    /// The requested type dimension cannot be represented by this model.
    UnsupportedDimensions { dimensions: usize, maximum: usize },
    /// A packed integer has set bits outside the declared dimension.
    ValueOutOfRange { value: u128, dimensions: usize },
    /// An operation addressed a coordinate outside the value.
    AxisOutOfRange { axis: usize, dimensions: usize },
    /// An axis order was not a complete permutation.
    InvalidPermutation,
    /// A controlled flip attempted to use one axis for both roles.
    ControlEqualsTarget { axis: usize },
    /// Enumerating the complete state space would exceed the reference bound.
    EnumerationTooLarge { dimensions: usize, maximum: usize },
}

impl fmt::Display for DimBitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::UnsupportedDimensions {
                dimensions,
                maximum,
            } => write!(
                formatter,
                "dimension B^{dimensions} is unsupported; expected 1..={maximum}"
            ),
            Self::ValueOutOfRange { value, dimensions } => {
                write!(formatter, "value {value} does not fit in B^{dimensions}")
            }
            Self::AxisOutOfRange { axis, dimensions } => {
                write!(formatter, "axis {axis} is outside B^{dimensions}")
            }
            Self::InvalidPermutation => write!(formatter, "axes are not a permutation"),
            Self::ControlEqualsTarget { axis } => {
                write!(formatter, "control and target are both axis {axis}")
            }
            Self::EnumerationTooLarge {
                dimensions,
                maximum,
            } => write!(
                formatter,
                "enumerating B^{dimensions} exceeds the configured maximum B^{maximum}"
            ),
        }
    }
}

impl Error for DimBitError {}
