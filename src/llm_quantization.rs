//! Four-state LLM weight-codebook and matrix-vector reference lowerings.

use crate::DimBit;
use std::array;
use std::error::Error;
use std::fmt;

/// An unrestricted ordered four-entry reconstruction codebook.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct FourStateCodebook {
    entries: [i64; 4],
}

impl FourStateCodebook {
    /// Constructs entries ordered `00`, `10`, `01`, `11`.
    #[must_use]
    pub const fn new(entries: [i64; 4]) -> Self {
        Self { entries }
    }

    /// Returns entries ordered `00`, `10`, `01`, `11`.
    #[must_use]
    pub const fn entries(self) -> [i64; 4] {
        self.entries
    }

    /// Reconstructs the value selected by a Squarebit.
    #[must_use]
    pub const fn reconstruct(self, index: DimBit<2>) -> i64 {
        self.entries[index.value() as usize]
    }

    /// Derives an exact additive decomposition when the entries form a parallelogram.
    ///
    /// # Errors
    ///
    /// Returns [`LlmQuantizationError::NonSeparableCodebook`] when the four
    /// entries need an interaction, or an arithmetic error when a coefficient
    /// cannot be represented as `i64`.
    pub fn try_axis_additive(self) -> Result<AxisAdditiveCodebook, LlmQuantizationError> {
        let [base, horizontal_entry, vertical_entry, corner_entry] = self.entries;
        let horizontal_delta = checked_i64(i128::from(horizontal_entry) - i128::from(base))?;
        let vertical_delta = checked_i64(i128::from(vertical_entry) - i128::from(base))?;
        if i128::from(base) + i128::from(corner_entry)
            != i128::from(horizontal_entry) + i128::from(vertical_entry)
        {
            return Err(LlmQuantizationError::NonSeparableCodebook);
        }
        Ok(AxisAdditiveCodebook {
            base,
            x_delta: horizontal_delta,
            y_delta: vertical_delta,
        })
    }

    /// Derives the exact base, axis, and interaction coefficients.
    ///
    /// # Errors
    ///
    /// Returns an arithmetic error when a derived coefficient cannot be
    /// represented as `i64`.
    pub fn try_axis_interaction(self) -> Result<AxisInteractionCodebook, LlmQuantizationError> {
        let [base, horizontal_entry, vertical_entry, corner_entry] = self.entries;
        let horizontal_delta = checked_i64(i128::from(horizontal_entry) - i128::from(base))?;
        let vertical_delta = checked_i64(i128::from(vertical_entry) - i128::from(base))?;
        let additive_corner =
            i128::from(base) + i128::from(horizontal_delta) + i128::from(vertical_delta);
        let interaction_delta = checked_i64(i128::from(corner_entry) - additive_corner)?;
        Ok(AxisInteractionCodebook {
            base,
            x_delta: horizontal_delta,
            y_delta: vertical_delta,
            xy_delta: interaction_delta,
        })
    }
}

/// A separable codebook `base + x*x_delta + y*y_delta`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AxisAdditiveCodebook {
    pub base: i64,
    pub x_delta: i64,
    pub y_delta: i64,
}

impl AxisAdditiveCodebook {
    /// Reconstructs one codebook value with checked signed arithmetic.
    ///
    /// # Errors
    ///
    /// Returns an arithmetic error when reconstruction exceeds `i64`.
    pub fn reconstruct(self, index: DimBit<2>) -> Result<i64, LlmQuantizationError> {
        let [x, y] = index.coordinates();
        let with_x = conditional_add(self.base, self.x_delta, x)?;
        conditional_add(with_x, self.y_delta, y)
    }
}

/// A complete codebook `base + x*dx + y*dy + x*y*dxy`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AxisInteractionCodebook {
    pub base: i64,
    pub x_delta: i64,
    pub y_delta: i64,
    pub xy_delta: i64,
}

impl AxisInteractionCodebook {
    /// Reconstructs one codebook value with checked signed arithmetic.
    ///
    /// # Errors
    ///
    /// Returns an arithmetic error when reconstruction exceeds `i64`.
    pub fn reconstruct(self, index: DimBit<2>) -> Result<i64, LlmQuantizationError> {
        let [x, y] = index.coordinates();
        let with_x = conditional_add(self.base, self.x_delta, x)?;
        let with_y = conditional_add(with_x, self.y_delta, y)?;
        conditional_add(with_y, self.xy_delta, x && y)
    }
}

/// An ordinal affine INT2 codebook `zero + packed_index*step`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UniformInt2Codebook {
    pub zero: i64,
    pub step: i64,
}

impl UniformInt2Codebook {
    /// Materializes the corresponding unrestricted codebook.
    ///
    /// # Errors
    ///
    /// Returns an arithmetic error when any entry exceeds `i64`.
    pub fn try_unrestricted(self) -> Result<FourStateCodebook, LlmQuantizationError> {
        let entries = [
            self.reconstruct_ordinal(0)?,
            self.reconstruct_ordinal(1)?,
            self.reconstruct_ordinal(2)?,
            self.reconstruct_ordinal(3)?,
        ];
        Ok(FourStateCodebook::new(entries))
    }

    fn reconstruct_ordinal(self, ordinal: i64) -> Result<i64, LlmQuantizationError> {
        self.step
            .checked_mul(ordinal)
            .and_then(|offset| self.zero.checked_add(offset))
            .ok_or(LlmQuantizationError::ArithmeticOverflow)
    }
}

/// Unweighted semantic operations for one matrix-vector lowering.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LlmMatVecCost {
    pub index_reads: u128,
    pub lookup_reads: u128,
    pub axis_tests: u128,
    pub packed_bit_extractions: u128,
    pub interaction_evaluations: u128,
    pub decode_multiplications: u128,
    pub decode_additions: u128,
    pub conditional_additions: u128,
    pub activation_multiplications: u128,
    pub accumulator_additions: u128,
}

/// Exact matrix-vector output and its unweighted operation vector.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LlmMatVecTrace<const R: usize> {
    pub output: [i128; R],
    pub cost: LlmMatVecCost,
}

/// Unweighted operations for one groupwise low-bit dot product.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct LlmGroupedDotCost {
    pub squarebit_index_reads: u128,
    pub packed_index_reads: u128,
    pub lookup_reads: u128,
    pub axis_tests: u128,
    pub packed_bit_extractions: u128,
    pub interaction_evaluations: u128,
    pub activation_sum_additions: u128,
    pub per_weight_multiplications: u128,
    pub coefficient_multiplications: u128,
    pub result_additions: u128,
}

/// Exact grouped dot-product result and unweighted operation vector.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LlmGroupedDotTrace {
    pub result: i128,
    pub cost: LlmGroupedDotCost,
}

/// Typed incompatibility or checked arithmetic failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LlmQuantizationError {
    NonSeparableCodebook,
    EmptyGroup,
    InvalidPackedIndex { value: u8 },
    ArithmeticOverflow,
}

impl fmt::Display for LlmQuantizationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NonSeparableCodebook => write!(formatter, "codebook is not axis-additive"),
            Self::EmptyGroup => write!(formatter, "LLM quantization group is empty"),
            Self::InvalidPackedIndex { value } => {
                write!(formatter, "packed index {value} is outside 0..=3")
            }
            Self::ArithmeticOverflow => write!(formatter, "LLM quantization arithmetic overflowed"),
        }
    }
}

impl Error for LlmQuantizationError {}

/// Traces an independently reconstructed lookup dot product for one group.
///
/// # Errors
///
/// Returns an error for an empty group or checked result overflow.
pub fn trace_grouped_lookup_dot<const N: usize>(
    indices: &[DimBit<2>; N],
    activations: &[i64; N],
    codebook: FourStateCodebook,
) -> Result<LlmGroupedDotTrace, LlmQuantizationError> {
    require_nonempty::<N>()?;
    let mut result = 0_i128;
    let mut cost = LlmGroupedDotCost::default();
    for (&index, &activation) in indices.iter().zip(activations) {
        let product = i128::from(codebook.reconstruct(index)) * i128::from(activation);
        result = checked_i128_add(result, product)?;
        cost.squarebit_index_reads = checked_count(cost.squarebit_index_reads, 1)?;
        cost.lookup_reads = checked_count(cost.lookup_reads, 1)?;
        cost.per_weight_multiplications = checked_count(cost.per_weight_multiplications, 1)?;
        cost.result_additions = checked_count(cost.result_additions, 1)?;
    }
    Ok(LlmGroupedDotTrace { result, cost })
}

/// Traces a group factored through Squarebit X and Y activation sums.
///
/// # Errors
///
/// Returns an error for an empty group or checked sum, product, or result overflow.
pub fn trace_grouped_axis_dot<const N: usize>(
    indices: &[DimBit<2>; N],
    activations: &[i64; N],
    codebook: AxisAdditiveCodebook,
) -> Result<LlmGroupedDotTrace, LlmQuantizationError> {
    require_nonempty::<N>()?;
    let mut sums = [0_i128; 3];
    let mut cost = LlmGroupedDotCost::default();
    for (&index, &activation) in indices.iter().zip(activations) {
        let [x, y] = index.coordinates();
        add_activation(&mut sums[0], activation, true, &mut cost)?;
        add_activation(&mut sums[1], activation, x, &mut cost)?;
        add_activation(&mut sums[2], activation, y, &mut cost)?;
        cost.squarebit_index_reads = checked_count(cost.squarebit_index_reads, 1)?;
        cost.axis_tests = checked_count(cost.axis_tests, 2)?;
    }
    finish_grouped_dot(
        [codebook.base, codebook.x_delta, codebook.y_delta],
        sums,
        cost,
    )
}

/// Traces the same factorization from conventional packed two-bit indices.
///
/// # Errors
///
/// Returns an error for an empty group, an index outside `0..=3`, or checked
/// sum, product, or result overflow.
pub fn trace_grouped_packed_bitplane_dot<const N: usize>(
    indices: &[u8; N],
    activations: &[i64; N],
    codebook: AxisAdditiveCodebook,
) -> Result<LlmGroupedDotTrace, LlmQuantizationError> {
    require_nonempty::<N>()?;
    if let Some(&value) = indices.iter().find(|&&value| value > 3) {
        return Err(LlmQuantizationError::InvalidPackedIndex { value });
    }
    let mut sums = [0_i128; 3];
    let mut cost = LlmGroupedDotCost::default();
    for (&index, &activation) in indices.iter().zip(activations) {
        add_activation(&mut sums[0], activation, true, &mut cost)?;
        add_activation(&mut sums[1], activation, index & 1 != 0, &mut cost)?;
        add_activation(&mut sums[2], activation, index & 2 != 0, &mut cost)?;
        cost.packed_index_reads = checked_count(cost.packed_index_reads, 1)?;
        cost.packed_bit_extractions = checked_count(cost.packed_bit_extractions, 2)?;
    }
    finish_grouped_dot(
        [codebook.base, codebook.x_delta, codebook.y_delta],
        sums,
        cost,
    )
}

/// Traces a group factored through X, Y, and X-AND-Y activation sums.
///
/// # Errors
///
/// Returns an error for an empty group or checked sum, product, or result overflow.
pub fn trace_grouped_interaction_dot<const N: usize>(
    indices: &[DimBit<2>; N],
    activations: &[i64; N],
    codebook: AxisInteractionCodebook,
) -> Result<LlmGroupedDotTrace, LlmQuantizationError> {
    require_nonempty::<N>()?;
    let mut sums = [0_i128; 4];
    let mut cost = LlmGroupedDotCost::default();
    for (&index, &activation) in indices.iter().zip(activations) {
        let [x, y] = index.coordinates();
        add_activation(&mut sums[0], activation, true, &mut cost)?;
        add_activation(&mut sums[1], activation, x, &mut cost)?;
        add_activation(&mut sums[2], activation, y, &mut cost)?;
        add_activation(&mut sums[3], activation, x && y, &mut cost)?;
        cost.squarebit_index_reads = checked_count(cost.squarebit_index_reads, 1)?;
        cost.axis_tests = checked_count(cost.axis_tests, 2)?;
        cost.interaction_evaluations = checked_count(cost.interaction_evaluations, 1)?;
    }
    finish_grouped_dot(
        [
            codebook.base,
            codebook.x_delta,
            codebook.y_delta,
            codebook.xy_delta,
        ],
        sums,
        cost,
    )
}

/// Traces unrestricted four-entry lookup followed by multiply-accumulate.
///
/// # Errors
///
/// Returns an arithmetic error when an accumulator overflows.
pub fn trace_lookup_matvec<const C: usize, const R: usize>(
    indices: &[[DimBit<2>; C]; R],
    activations: &[i64; C],
    codebook: FourStateCodebook,
) -> Result<LlmMatVecTrace<R>, LlmQuantizationError> {
    trace_matvec(indices, activations, |index| {
        let cost = LlmMatVecCost {
            lookup_reads: 1,
            ..LlmMatVecCost::default()
        };
        Ok((codebook.reconstruct(index), cost))
    })
}

/// Traces separable axis decoding followed by multiply-accumulate.
///
/// # Errors
///
/// Returns an arithmetic error when reconstruction or accumulation overflows.
pub fn trace_axis_additive_matvec<const C: usize, const R: usize>(
    indices: &[[DimBit<2>; C]; R],
    activations: &[i64; C],
    codebook: AxisAdditiveCodebook,
) -> Result<LlmMatVecTrace<R>, LlmQuantizationError> {
    trace_matvec(indices, activations, |index| {
        let [x, y] = index.coordinates();
        let cost = LlmMatVecCost {
            axis_tests: 2,
            conditional_additions: u128::from(x) + u128::from(y),
            ..LlmMatVecCost::default()
        };
        Ok((codebook.reconstruct(index)?, cost))
    })
}

/// Traces axis-plus-interaction decoding followed by multiply-accumulate.
///
/// # Errors
///
/// Returns an arithmetic error when reconstruction or accumulation overflows.
pub fn trace_axis_interaction_matvec<const C: usize, const R: usize>(
    indices: &[[DimBit<2>; C]; R],
    activations: &[i64; C],
    codebook: AxisInteractionCodebook,
) -> Result<LlmMatVecTrace<R>, LlmQuantizationError> {
    trace_matvec(indices, activations, |index| {
        let [x, y] = index.coordinates();
        let cost = LlmMatVecCost {
            axis_tests: 2,
            interaction_evaluations: 1,
            conditional_additions: u128::from(x) + u128::from(y) + u128::from(x && y),
            ..LlmMatVecCost::default()
        };
        Ok((codebook.reconstruct(index)?, cost))
    })
}

/// Traces packed ordinal INT2 decoding followed by multiply-accumulate.
///
/// # Errors
///
/// Returns an arithmetic error when reconstruction or accumulation overflows.
pub fn trace_uniform_int2_matvec<const C: usize, const R: usize>(
    indices: &[[DimBit<2>; C]; R],
    activations: &[i64; C],
    codebook: UniformInt2Codebook,
) -> Result<LlmMatVecTrace<R>, LlmQuantizationError> {
    trace_matvec(indices, activations, |index| {
        let cost = LlmMatVecCost {
            packed_bit_extractions: 2,
            decode_multiplications: 1,
            decode_additions: 1,
            ..LlmMatVecCost::default()
        };
        let ordinal =
            i64::try_from(index.value()).map_err(|_| LlmQuantizationError::ArithmeticOverflow)?;
        Ok((codebook.reconstruct_ordinal(ordinal)?, cost))
    })
}

fn trace_matvec<const C: usize, const R: usize>(
    indices: &[[DimBit<2>; C]; R],
    activations: &[i64; C],
    mut decode: impl FnMut(DimBit<2>) -> Result<(i64, LlmMatVecCost), LlmQuantizationError>,
) -> Result<LlmMatVecTrace<R>, LlmQuantizationError> {
    let mut cost = LlmMatVecCost::default();
    let mut output = array::from_fn(|_| 0_i128);
    for (row_output, row) in output.iter_mut().zip(indices) {
        for (&index, &activation) in row.iter().zip(activations) {
            let (weight, decode_cost) = decode(index)?;
            cost = cost.checked_add(decode_cost)?;
            cost.index_reads = checked_count(cost.index_reads, 1)?;
            cost.activation_multiplications = checked_count(cost.activation_multiplications, 1)?;
            cost.accumulator_additions = checked_count(cost.accumulator_additions, 1)?;
            let product = i128::from(weight) * i128::from(activation);
            *row_output = row_output
                .checked_add(product)
                .ok_or(LlmQuantizationError::ArithmeticOverflow)?;
        }
    }
    Ok(LlmMatVecTrace { output, cost })
}

impl LlmMatVecCost {
    fn checked_add(self, other: Self) -> Result<Self, LlmQuantizationError> {
        Ok(Self {
            index_reads: checked_count(self.index_reads, other.index_reads)?,
            lookup_reads: checked_count(self.lookup_reads, other.lookup_reads)?,
            axis_tests: checked_count(self.axis_tests, other.axis_tests)?,
            packed_bit_extractions: checked_count(
                self.packed_bit_extractions,
                other.packed_bit_extractions,
            )?,
            interaction_evaluations: checked_count(
                self.interaction_evaluations,
                other.interaction_evaluations,
            )?,
            decode_multiplications: checked_count(
                self.decode_multiplications,
                other.decode_multiplications,
            )?,
            decode_additions: checked_count(self.decode_additions, other.decode_additions)?,
            conditional_additions: checked_count(
                self.conditional_additions,
                other.conditional_additions,
            )?,
            activation_multiplications: checked_count(
                self.activation_multiplications,
                other.activation_multiplications,
            )?,
            accumulator_additions: checked_count(
                self.accumulator_additions,
                other.accumulator_additions,
            )?,
        })
    }
}

fn require_nonempty<const N: usize>() -> Result<(), LlmQuantizationError> {
    if N == 0 {
        Err(LlmQuantizationError::EmptyGroup)
    } else {
        Ok(())
    }
}

fn add_activation(
    sum: &mut i128,
    activation: i64,
    selected: bool,
    cost: &mut LlmGroupedDotCost,
) -> Result<(), LlmQuantizationError> {
    if selected {
        *sum = checked_i128_add(*sum, i128::from(activation))?;
        cost.activation_sum_additions = checked_count(cost.activation_sum_additions, 1)?;
    }
    Ok(())
}

fn finish_grouped_dot<const K: usize>(
    coefficients: [i64; K],
    sums: [i128; K],
    mut cost: LlmGroupedDotCost,
) -> Result<LlmGroupedDotTrace, LlmQuantizationError> {
    let mut result = 0_i128;
    for (coefficient, sum) in coefficients.into_iter().zip(sums) {
        let product = i128::from(coefficient)
            .checked_mul(sum)
            .ok_or(LlmQuantizationError::ArithmeticOverflow)?;
        result = checked_i128_add(result, product)?;
        cost.coefficient_multiplications = checked_count(cost.coefficient_multiplications, 1)?;
        cost.result_additions = checked_count(cost.result_additions, 1)?;
    }
    Ok(LlmGroupedDotTrace { result, cost })
}

fn conditional_add(value: i64, delta: i64, condition: bool) -> Result<i64, LlmQuantizationError> {
    if condition {
        value
            .checked_add(delta)
            .ok_or(LlmQuantizationError::ArithmeticOverflow)
    } else {
        Ok(value)
    }
}

fn checked_i64(value: i128) -> Result<i64, LlmQuantizationError> {
    i64::try_from(value).map_err(|_| LlmQuantizationError::ArithmeticOverflow)
}

fn checked_i128_add(left: i128, right: i128) -> Result<i128, LlmQuantizationError> {
    left.checked_add(right)
        .ok_or(LlmQuantizationError::ArithmeticOverflow)
}

fn checked_count(left: u128, right: u128) -> Result<u128, LlmQuantizationError> {
    left.checked_add(right)
        .ok_or(LlmQuantizationError::ArithmeticOverflow)
}
