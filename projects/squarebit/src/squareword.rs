//! Fixed-width words composed of two-coordinate Squarebit cells.

use crate::{DimBit, DimBitError, MAX_DIMENSIONS};
use std::array;

/// A word of `N` Squarebit cells, interpreted as independent X and Y lanes.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SquareWord<const N: usize> {
    x: DimBit<N>,
    y: DimBit<N>,
}

/// Result of one wrapping lane addition.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LaneAddResult<const N: usize> {
    /// Word containing the wrapped lane result and the unchanged other lane.
    pub word: SquareWord<N>,
    /// Carry beyond cell `N - 1`.
    pub carry_out: bool,
}

impl<const N: usize> SquareWord<N> {
    /// Constructs a Squareword from packed X and Y lanes.
    ///
    /// # Errors
    ///
    /// Returns an error when either lane is invalid for `B^N`.
    pub fn new(x: u128, y: u128) -> Result<Self, DimBitError> {
        Ok(Self {
            x: DimBit::new(x)?,
            y: DimBit::new(y)?,
        })
    }

    /// Constructs a Squareword from two already validated lanes.
    #[must_use]
    pub const fn from_lanes(x: DimBit<N>, y: DimBit<N>) -> Self {
        Self { x, y }
    }

    /// Constructs a Squareword from cells ordered least to most significant.
    ///
    /// Cell coordinate zero enters X and coordinate one enters Y.
    ///
    /// # Errors
    ///
    /// Returns an error when `N` is unsupported.
    pub fn from_cells(cells: [DimBit<2>; N]) -> Result<Self, DimBitError> {
        let mut x = 0_u128;
        let mut y = 0_u128;
        for (index, cell) in cells.into_iter().enumerate() {
            if cell.value() & 1 != 0 {
                x |= 1_u128 << index;
            }
            if cell.value() & 2 != 0 {
                y |= 1_u128 << index;
            }
        }
        Self::new(x, y)
    }

    /// Returns the X lane.
    #[must_use]
    pub const fn x(self) -> DimBit<N> {
        self.x
    }

    /// Returns the Y lane, the imaginary coefficient in complex mode.
    #[must_use]
    pub const fn y(self) -> DimBit<N> {
        self.y
    }

    /// Returns cells ordered least to most significant.
    #[must_use]
    pub fn cells(self) -> [DimBit<2>; N] {
        array::from_fn(|index| {
            let x = self.x.value() & (1_u128 << index) != 0;
            let y = self.y.value() & (1_u128 << index) != 0;
            DimBit::from_validated_value(u128::from(x) | (u128::from(y) << 1))
        })
    }

    /// Complements the X lane without carry.
    #[must_use]
    pub fn not_x(self) -> Self {
        Self {
            x: !self.x,
            y: self.y,
        }
    }

    /// Complements the Y lane without carry.
    #[must_use]
    pub fn not_y(self) -> Self {
        Self {
            x: self.x,
            y: !self.y,
        }
    }

    /// Complements both lanes without carry.
    #[must_use]
    pub fn not_xy(self) -> Self {
        Self {
            x: !self.x,
            y: !self.y,
        }
    }

    /// Adds one operand and carry input to X modulo `2^N`.
    #[must_use]
    pub fn adc_x(self, addend: DimBit<N>, carry_in: bool) -> LaneAddResult<N> {
        let (value, carry_out) = add_lane::<N>(self.x.value(), addend.value(), carry_in);
        LaneAddResult {
            word: Self {
                x: valid_lane(value),
                y: self.y,
            },
            carry_out,
        }
    }

    /// Adds one operand and carry input to Y modulo `2^N`.
    #[must_use]
    pub fn adc_y(self, addend: DimBit<N>, carry_in: bool) -> LaneAddResult<N> {
        let (value, carry_out) = add_lane::<N>(self.y.value(), addend.value(), carry_in);
        LaneAddResult {
            word: Self {
                x: self.x,
                y: valid_lane(value),
            },
            carry_out,
        }
    }

    /// Increments X modulo `2^N` and reports carry out.
    #[must_use]
    pub fn inc_x(self) -> LaneAddResult<N> {
        self.adc_x(valid_lane(0), true)
    }

    /// Increments Y modulo `2^N` and reports carry out.
    #[must_use]
    pub fn inc_y(self) -> LaneAddResult<N> {
        self.adc_y(valid_lane(0), true)
    }

    /// Applies wrapping two's-complement negation to X.
    #[must_use]
    pub fn neg_x_wrapping(self) -> Self {
        self.not_x().inc_x().word
    }

    /// Applies wrapping two's-complement negation to Y.
    #[must_use]
    pub fn neg_y_wrapping(self) -> Self {
        self.not_y().inc_y().word
    }

    /// Adds independent operands to X and Y modulo `2^N`.
    #[must_use]
    pub fn add_xy_wrapping(self, x_addend: DimBit<N>, y_addend: DimBit<N>) -> Self {
        self.adc_x(x_addend, false).word.adc_y(y_addend, false).word
    }

    /// Multiplies the complex interpretation `(X + Yi)` by `i`.
    #[must_use]
    pub fn mul_i_wrapping(self) -> Self {
        Self {
            x: valid_lane(wrapping_neg::<N>(self.y.value())),
            y: self.x,
        }
    }

    /// Returns the complex conjugate `(X - Yi)`.
    #[must_use]
    pub fn conjugate_wrapping(self) -> Self {
        self.neg_y_wrapping()
    }

    /// Computes direct wrapping complex multiplication.
    #[must_use]
    pub fn cmul_wrapping(self, rhs: Self) -> Self {
        let ac = wrapping_mul::<N>(self.x.value(), rhs.x.value());
        let bd = wrapping_mul::<N>(self.y.value(), rhs.y.value());
        let ad = wrapping_mul::<N>(self.x.value(), rhs.y.value());
        let bc = wrapping_mul::<N>(self.y.value(), rhs.x.value());
        Self {
            x: valid_lane(wrapping_sub::<N>(ac, bd)),
            y: valid_lane(wrapping_add::<N>(ad, bc)),
        }
    }

    /// Computes wrapping complex multiplication using Gauss's three products.
    #[must_use]
    pub fn cmul_gauss_wrapping(self, rhs: Self) -> Self {
        let p = wrapping_mul::<N>(self.x.value(), rhs.x.value());
        let q = wrapping_mul::<N>(self.y.value(), rhs.y.value());
        let left_sum = wrapping_add::<N>(self.x.value(), self.y.value());
        let right_sum = wrapping_add::<N>(rhs.x.value(), rhs.y.value());
        let r = wrapping_mul::<N>(left_sum, right_sum);
        Self {
            x: valid_lane(wrapping_sub::<N>(p, q)),
            y: valid_lane(wrapping_sub::<N>(wrapping_sub::<N>(r, p), q)),
        }
    }

    /// Computes wrapping complex multiply-accumulate `self + left * right`.
    #[must_use]
    pub fn cmac_wrapping(self, left: Self, right: Self) -> Self {
        let product = left.cmul_wrapping(right);
        self.add_xy_wrapping(product.x, product.y)
    }

    /// Computes the wrapping complex square.
    #[must_use]
    pub fn csquare_wrapping(self) -> Self {
        self.cmul_wrapping(self)
    }

    /// Computes wrapping squared magnitude `X^2 + Y^2`.
    #[must_use]
    pub fn norm2_wrapping(self) -> DimBit<N> {
        let x2 = wrapping_mul::<N>(self.x.value(), self.x.value());
        let y2 = wrapping_mul::<N>(self.y.value(), self.y.value());
        valid_lane(wrapping_add::<N>(x2, y2))
    }
}

fn add_lane<const N: usize>(left: u128, right: u128, carry_in: bool) -> (u128, bool) {
    let (partial, first_carry) = left.overflowing_add(right);
    let (sum, second_carry) = partial.overflowing_add(u128::from(carry_in));
    if N == MAX_DIMENSIONS {
        (sum, first_carry || second_carry)
    } else {
        let carry_out = sum & (1_u128 << N) != 0;
        (sum & lane_mask::<N>(), carry_out)
    }
}

fn wrapping_add<const N: usize>(left: u128, right: u128) -> u128 {
    left.wrapping_add(right) & lane_mask::<N>()
}

fn wrapping_sub<const N: usize>(left: u128, right: u128) -> u128 {
    left.wrapping_sub(right) & lane_mask::<N>()
}

fn wrapping_mul<const N: usize>(left: u128, right: u128) -> u128 {
    left.wrapping_mul(right) & lane_mask::<N>()
}

fn wrapping_neg<const N: usize>(value: u128) -> u128 {
    value.wrapping_neg() & lane_mask::<N>()
}

fn valid_lane<const N: usize>(value: u128) -> DimBit<N> {
    DimBit::from_validated_value(value)
}

const fn lane_mask<const N: usize>() -> u128 {
    if N == MAX_DIMENSIONS {
        u128::MAX
    } else {
        (1_u128 << N) - 1
    }
}
