//! Canonical reduced-row-echelon form over three exact `GF(4)` backends.

use crate::{Gf4, Gf4Matrix, SquareGrid};
use std::array;
use std::error::Error;
use std::fmt;

/// Arithmetic representation used by an elimination trace.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Gf4EliminationBackend {
    /// Validated field values and abstract field operations.
    TypedField,
    /// Ordinary packed two-bit values using multiplication and inverse tables.
    PackedLut,
    /// Explicit X/Y coefficients using Boolean formulas.
    XyCoefficient,
}

/// Unweighted work observed while computing reduced-row-echelon form.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Gf4EliminationCost {
    /// Entries examined while searching for pivots.
    pub pivot_searches: u64,
    /// Tests of whether a field symbol is zero.
    pub zero_tests: u64,
    /// Complete row swaps.
    pub row_swaps: u64,
    /// Abstract field inversions.
    pub field_inversions: u64,
    /// Abstract field multiplications.
    pub field_multiplications: u64,
    /// Abstract field additions.
    pub field_additions: u64,
    /// Single-bit ANDs in the X/Y backend.
    pub coefficient_ands: u64,
    /// Single-bit XORs in the X/Y backend.
    pub coefficient_xors: u64,
    /// Packed two-bit XORs in the packed backend.
    pub packed_xors: u64,
    /// Multiplication or inverse table reads in the packed backend.
    pub table_lookups: u64,
    /// Static lookup-table footprint, not multiplied by use count.
    pub lookup_table_bits: u64,
    /// Logical matrix-symbol reads.
    pub symbol_reads: u64,
    /// Logical matrix-symbol writes.
    pub symbol_writes: u64,
}

/// Canonical elimination result and its representation-specific trace.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Gf4EliminationOutcome<const C: usize, const R: usize> {
    /// Canonical reduced-row-echelon form.
    pub rref: Gf4Matrix<C, R>,
    /// Number of pivots.
    pub rank: usize,
    /// Pivot columns in strictly increasing order.
    pub pivot_columns: Vec<usize>,
    /// Arithmetic representation used by the trace.
    pub backend: Gf4EliminationBackend,
    /// Unweighted observed work.
    pub cost: Gf4EliminationCost,
}

/// Computes canonical RREF with the typed field backend.
#[must_use]
pub fn rref_gf4<const C: usize, const R: usize>(
    matrix: &Gf4Matrix<C, R>,
) -> Gf4EliminationOutcome<C, R> {
    let (entries, pivot_columns, cost) = eliminate::<TypedBackend, C, R>(*matrix.entries());
    outcome(
        entries,
        pivot_columns,
        Gf4EliminationBackend::TypedField,
        cost,
        |value| value,
    )
}

/// Computes canonical RREF from ordinary packed two-bit symbols.
///
/// # Errors
///
/// Returns an error for a zero dimension or the first entry greater than three.
pub fn rref_packed_gf4<const C: usize, const R: usize>(
    entries: [[u8; C]; R],
) -> Result<Gf4EliminationOutcome<C, R>, Gf4EliminationError> {
    if C == 0 || R == 0 {
        return Err(Gf4EliminationError::UnsupportedDimensions {
            columns: C,
            rows: R,
        });
    }
    for (row, values) in entries.iter().enumerate() {
        for (column, value) in values.iter().copied().enumerate() {
            if value > 3 {
                return Err(Gf4EliminationError::InvalidPackedValue { row, column, value });
            }
        }
    }

    let (entries, pivot_columns, mut cost) = eliminate::<PackedBackend, C, R>(entries);
    cost.lookup_table_bits = 40;
    Ok(outcome(
        entries,
        pivot_columns,
        Gf4EliminationBackend::PackedLut,
        cost,
        |value| Gf4::ELEMENTS[usize::from(value)],
    ))
}

/// Computes canonical RREF using explicit Squarebit X/Y coefficients.
#[must_use]
pub fn rref_squaregrid_gf4<const C: usize, const R: usize>(
    grid: SquareGrid<C, R>,
) -> Gf4EliminationOutcome<C, R> {
    let x = grid.x_plane();
    let y = grid.y_plane();
    let entries = array::from_fn(|row| {
        array::from_fn(|column| Coefficients {
            constant: x[row][column],
            alpha: y[row][column],
        })
    });
    let (entries, pivot_columns, cost) = eliminate::<CoefficientBackend, C, R>(entries);
    outcome(
        entries,
        pivot_columns,
        Gf4EliminationBackend::XyCoefficient,
        cost,
        Coefficients::into_gf4,
    )
}

/// Checks the structural laws of reduced-row-echelon form.
#[must_use]
pub fn is_gf4_rref<const C: usize, const R: usize>(matrix: &Gf4Matrix<C, R>) -> bool {
    let entries = matrix.entries();
    let mut previous_pivot = None;
    let mut saw_zero_row = false;

    for row in 0..R {
        let pivot = (0..C).find(|&column| entries[row][column] != Gf4::ZERO);
        let Some(pivot_column) = pivot else {
            saw_zero_row = true;
            continue;
        };
        if saw_zero_row
            || previous_pivot.is_some_and(|previous| pivot_column <= previous)
            || entries[row][pivot_column] != Gf4::ONE
        {
            return false;
        }
        for (other_row, values) in entries.iter().enumerate() {
            if other_row != row && values[pivot_column] != Gf4::ZERO {
                return false;
            }
        }
        previous_pivot = Some(pivot_column);
    }
    true
}

fn outcome<S: Copy, const C: usize, const R: usize>(
    entries: [[S; C]; R],
    pivot_columns: Vec<usize>,
    backend: Gf4EliminationBackend,
    cost: Gf4EliminationCost,
    convert: impl Fn(S) -> Gf4,
) -> Gf4EliminationOutcome<C, R> {
    let normalized = array::from_fn(|row| array::from_fn(|column| convert(entries[row][column])));
    Gf4EliminationOutcome {
        rref: Gf4Matrix::from_validated(normalized),
        rank: pivot_columns.len(),
        pivot_columns,
        backend,
        cost,
    }
}

fn eliminate<B: Backend, const C: usize, const R: usize>(
    mut entries: [[B::Symbol; C]; R],
) -> ([[B::Symbol; C]; R], Vec<usize>, Gf4EliminationCost) {
    let mut cost = Gf4EliminationCost::default();
    let mut pivot_columns = Vec::new();
    let mut pivot_row = 0;

    for column in 0..C {
        if pivot_row == R {
            break;
        }
        let mut selected_row = None;
        for (candidate, candidate_entries) in entries.iter().enumerate().skip(pivot_row) {
            cost.pivot_searches += 1;
            cost.zero_tests += 1;
            cost.symbol_reads += 1;
            if !B::is_zero(candidate_entries[column]) {
                selected_row = Some(candidate);
                break;
            }
        }
        let Some(selected_row) = selected_row else {
            continue;
        };

        if selected_row != pivot_row {
            entries.swap(selected_row, pivot_row);
            cost.row_swaps += 1;
            for _ in 0..C {
                cost.symbol_reads += 2;
                cost.symbol_writes += 2;
            }
        }

        cost.symbol_reads += 1;
        let inverse = B::inverse_nonzero(entries[pivot_row][column], &mut cost);
        for value in &mut entries[pivot_row] {
            cost.symbol_reads += 1;
            *value = B::multiply(*value, inverse, &mut cost);
            cost.symbol_writes += 1;
        }

        let normalized_pivot = entries[pivot_row];
        for (row, target_entries) in entries.iter_mut().enumerate() {
            if row == pivot_row {
                continue;
            }
            cost.zero_tests += 1;
            cost.symbol_reads += 1;
            let factor = target_entries[column];
            if B::is_zero(factor) {
                continue;
            }
            for (target, pivot) in target_entries.iter_mut().zip(normalized_pivot) {
                cost.symbol_reads += 2;
                let product = B::multiply(factor, pivot, &mut cost);
                *target = B::add(*target, product, &mut cost);
                cost.symbol_writes += 1;
            }
        }

        pivot_columns.push(column);
        pivot_row += 1;
    }

    (entries, pivot_columns, cost)
}

trait Backend {
    type Symbol: Copy;

    fn is_zero(value: Self::Symbol) -> bool;
    fn inverse_nonzero(value: Self::Symbol, cost: &mut Gf4EliminationCost) -> Self::Symbol;
    fn multiply(
        left: Self::Symbol,
        right: Self::Symbol,
        cost: &mut Gf4EliminationCost,
    ) -> Self::Symbol;
    fn add(left: Self::Symbol, right: Self::Symbol, cost: &mut Gf4EliminationCost) -> Self::Symbol;
}

struct TypedBackend;

impl Backend for TypedBackend {
    type Symbol = Gf4;

    fn is_zero(value: Self::Symbol) -> bool {
        value == Gf4::ZERO
    }

    fn inverse_nonzero(value: Self::Symbol, cost: &mut Gf4EliminationCost) -> Self::Symbol {
        cost.field_inversions += 1;
        value
            .inverse()
            .expect("elimination calls inverse only for a nonzero pivot")
    }

    fn multiply(
        left: Self::Symbol,
        right: Self::Symbol,
        cost: &mut Gf4EliminationCost,
    ) -> Self::Symbol {
        cost.field_multiplications += 1;
        left * right
    }

    fn add(left: Self::Symbol, right: Self::Symbol, cost: &mut Gf4EliminationCost) -> Self::Symbol {
        cost.field_additions += 1;
        left + right
    }
}

struct PackedBackend;

impl Backend for PackedBackend {
    type Symbol = u8;

    fn is_zero(value: Self::Symbol) -> bool {
        value == 0
    }

    fn inverse_nonzero(value: Self::Symbol, cost: &mut Gf4EliminationCost) -> Self::Symbol {
        const INVERSE: [u8; 4] = [0, 1, 3, 2];
        cost.field_inversions += 1;
        cost.table_lookups += 1;
        INVERSE[usize::from(value)]
    }

    fn multiply(
        left: Self::Symbol,
        right: Self::Symbol,
        cost: &mut Gf4EliminationCost,
    ) -> Self::Symbol {
        const PRODUCT: [u8; 16] = [0, 0, 0, 0, 0, 1, 2, 3, 0, 2, 3, 1, 0, 3, 1, 2];
        cost.field_multiplications += 1;
        cost.table_lookups += 1;
        PRODUCT[usize::from(left) * 4 + usize::from(right)]
    }

    fn add(left: Self::Symbol, right: Self::Symbol, cost: &mut Gf4EliminationCost) -> Self::Symbol {
        cost.field_additions += 1;
        cost.packed_xors += 1;
        left ^ right
    }
}

#[derive(Clone, Copy)]
struct Coefficients {
    constant: bool,
    alpha: bool,
}

impl Coefficients {
    fn into_gf4(self) -> Gf4 {
        match (self.constant, self.alpha) {
            (false, false) => Gf4::ZERO,
            (true, false) => Gf4::ONE,
            (false, true) => Gf4::ALPHA,
            (true, true) => Gf4::ALPHA_PLUS_ONE,
        }
    }
}

struct CoefficientBackend;

impl Backend for CoefficientBackend {
    type Symbol = Coefficients;

    fn is_zero(value: Self::Symbol) -> bool {
        !value.constant && !value.alpha
    }

    fn inverse_nonzero(value: Self::Symbol, cost: &mut Gf4EliminationCost) -> Self::Symbol {
        cost.field_inversions += 1;
        cost.coefficient_xors += 1;
        Self::Symbol {
            constant: value.constant ^ value.alpha,
            alpha: value.alpha,
        }
    }

    fn multiply(
        left: Self::Symbol,
        right: Self::Symbol,
        cost: &mut Gf4EliminationCost,
    ) -> Self::Symbol {
        let constant_product = left.constant && right.constant;
        let alpha_product = left.alpha && right.alpha;
        let combined_product = (left.constant ^ left.alpha) && (right.constant ^ right.alpha);
        cost.field_multiplications += 1;
        cost.coefficient_ands += 3;
        cost.coefficient_xors += 4;
        Self::Symbol {
            constant: constant_product ^ alpha_product,
            alpha: combined_product ^ constant_product,
        }
    }

    fn add(left: Self::Symbol, right: Self::Symbol, cost: &mut Gf4EliminationCost) -> Self::Symbol {
        cost.field_additions += 1;
        cost.coefficient_xors += 2;
        Self::Symbol {
            constant: left.constant ^ right.constant,
            alpha: left.alpha ^ right.alpha,
        }
    }
}

/// Invalid packed elimination input.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Gf4EliminationError {
    /// Row and column counts must both be positive.
    UnsupportedDimensions { columns: usize, rows: usize },
    /// A packed input symbol used bits outside the two-bit representation.
    InvalidPackedValue {
        row: usize,
        column: usize,
        value: u8,
    },
}

impl fmt::Display for Gf4EliminationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::UnsupportedDimensions { columns, rows } => write!(
                formatter,
                "GF(4) elimination dimensions must be positive; received {rows}x{columns}"
            ),
            Self::InvalidPackedValue { row, column, value } => write!(
                formatter,
                "packed value {value} at ({row},{column}) is outside GF(4)"
            ),
        }
    }
}

impl Error for Gf4EliminationError {}
