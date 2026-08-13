//! Symbolic traces for equivalent `GF(4)` multiplication lowerings.

use crate::{Gf4, Gf4Matrix};
use std::array;

/// Exact implementation model selected for a `GF(4)` multiplication.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Gf4Lowering {
    /// Four coefficient ANDs and three coefficient XORs.
    CoefficientDirect,
    /// Three coefficient ANDs and four coefficient XORs.
    CoefficientThreeProduct,
    /// One lookup in the complete 16-entry packed multiplication table.
    PackedLut16,
}

/// Unweighted symbolic work for a scalar or matrix `GF(4)` operation.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Gf4LoweringCost {
    /// Abstract field multiplications performed.
    pub field_multiplications: u64,
    /// Abstract field additions performed.
    pub field_additions: u64,
    /// Single-bit ANDs in a coefficient-plane lowering.
    pub coefficient_ands: u64,
    /// Single-bit XORs in a coefficient-plane lowering.
    pub coefficient_xors: u64,
    /// Packed two-bit XORs in a packed-symbol lowering.
    pub packed_xors: u64,
    /// Reads from a packed multiplication lookup table.
    pub table_lookups: u64,
    /// Logical input-symbol loads in the declared matrix loop.
    pub symbol_loads: u64,
    /// Logical output-symbol stores in the declared matrix loop.
    pub symbol_stores: u64,
    /// Static multiplication-table footprint, not multiplied by use count.
    pub lookup_table_bits: u64,
    /// Maximum binary-gate path, or `None` when lookup latency is unspecified.
    pub binary_gate_depth: Option<u64>,
}

impl Gf4LoweringCost {
    fn merge_scalar(&mut self, scalar: Self) {
        self.field_multiplications += scalar.field_multiplications;
        self.field_additions += scalar.field_additions;
        self.coefficient_ands += scalar.coefficient_ands;
        self.coefficient_xors += scalar.coefficient_xors;
        self.packed_xors += scalar.packed_xors;
        self.table_lookups += scalar.table_lookups;
        self.lookup_table_bits = self.lookup_table_bits.max(scalar.lookup_table_bits);
    }

    fn record_addition(&mut self, lowering: Gf4Lowering) {
        self.field_additions += 1;
        match lowering {
            Gf4Lowering::CoefficientDirect | Gf4Lowering::CoefficientThreeProduct => {
                self.coefficient_xors += 2;
            }
            Gf4Lowering::PackedLut16 => self.packed_xors += 1,
        }
    }
}

/// Scalar multiplication result paired with its exact lowering trace.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Gf4MultiplyTrace {
    /// Field result.
    pub value: Gf4,
    /// Unweighted work vector.
    pub cost: Gf4LoweringCost,
}

/// Matrix multiplication result paired with its exact lowering trace.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Gf4MatrixMultiplyTrace<const C: usize, const R: usize> {
    /// Matrix result.
    pub value: Gf4Matrix<C, R>,
    /// Unweighted work vector.
    pub cost: Gf4LoweringCost,
}

/// Multiplies two field elements using the selected exact lowering.
#[must_use]
pub fn trace_gf4_multiply(left: Gf4, right: Gf4, lowering: Gf4Lowering) -> Gf4MultiplyTrace {
    match lowering {
        Gf4Lowering::CoefficientDirect => direct_product(left, right),
        Gf4Lowering::CoefficientThreeProduct => three_product(left, right),
        Gf4Lowering::PackedLut16 => lookup_product(left, right),
    }
}

/// Multiplies `R x C` by `C x K` using the selected scalar lowering.
///
/// Each output is initialized from its first product, so a dot product of
/// length `C` performs `C` field multiplications and `C-1` field additions.
#[must_use]
pub fn trace_gf4_matrix_multiply<const C: usize, const R: usize, const K: usize>(
    left: &Gf4Matrix<C, R>,
    right: &Gf4Matrix<K, C>,
    lowering: Gf4Lowering,
) -> Gf4MatrixMultiplyTrace<K, R> {
    let mut cost = Gf4LoweringCost::default();
    let entries = array::from_fn(|row| {
        array::from_fn(|column| {
            let mut accumulator = Gf4::ZERO;
            for inner in 0..C {
                cost.symbol_loads += 2;
                let product = trace_gf4_multiply(
                    left.entries()[row][inner],
                    right.entries()[inner][column],
                    lowering,
                );
                cost.merge_scalar(product.cost);
                if inner == 0 {
                    accumulator = product.value;
                } else {
                    accumulator = accumulator + product.value;
                    cost.record_addition(lowering);
                }
            }
            cost.symbol_stores += 1;
            accumulator
        })
    });

    cost.binary_gate_depth = coefficient_matrix_depth(lowering, C);
    Gf4MatrixMultiplyTrace {
        value: Gf4Matrix::from_validated(entries),
        cost,
    }
}

fn direct_product(left: Gf4, right: Gf4) -> Gf4MultiplyTrace {
    let (left_constant, left_alpha) = left.coefficients();
    let (right_constant, right_alpha) = right.coefficients();
    let constant_product = left_constant && right_constant;
    let alpha_product = left_alpha && right_alpha;
    let left_cross_product = left_constant && right_alpha;
    let right_cross_product = left_alpha && right_constant;
    let result_constant = constant_product ^ alpha_product;
    let result_alpha = left_cross_product ^ right_cross_product ^ alpha_product;
    Gf4MultiplyTrace {
        value: from_coefficients(result_constant, result_alpha),
        cost: Gf4LoweringCost {
            field_multiplications: 1,
            coefficient_ands: 4,
            coefficient_xors: 3,
            binary_gate_depth: Some(3),
            ..Gf4LoweringCost::default()
        },
    }
}

fn three_product(left: Gf4, right: Gf4) -> Gf4MultiplyTrace {
    let (left_constant, left_alpha) = left.coefficients();
    let (right_constant, right_alpha) = right.coefficients();
    let constant_product = left_constant && right_constant;
    let alpha_product = left_alpha && right_alpha;
    let combined_product = (left_constant ^ left_alpha) && (right_constant ^ right_alpha);
    let result_constant = constant_product ^ alpha_product;
    let result_alpha = combined_product ^ constant_product;
    Gf4MultiplyTrace {
        value: from_coefficients(result_constant, result_alpha),
        cost: Gf4LoweringCost {
            field_multiplications: 1,
            coefficient_ands: 3,
            coefficient_xors: 4,
            binary_gate_depth: Some(3),
            ..Gf4LoweringCost::default()
        },
    }
}

fn lookup_product(left: Gf4, right: Gf4) -> Gf4MultiplyTrace {
    const TABLE: [Gf4; 16] = [
        Gf4::ZERO,
        Gf4::ZERO,
        Gf4::ZERO,
        Gf4::ZERO,
        Gf4::ZERO,
        Gf4::ONE,
        Gf4::ALPHA,
        Gf4::ALPHA_PLUS_ONE,
        Gf4::ZERO,
        Gf4::ALPHA,
        Gf4::ALPHA_PLUS_ONE,
        Gf4::ONE,
        Gf4::ZERO,
        Gf4::ALPHA_PLUS_ONE,
        Gf4::ONE,
        Gf4::ALPHA,
    ];
    let index = usize::from(left.value()) * 4 + usize::from(right.value());
    Gf4MultiplyTrace {
        value: TABLE[index],
        cost: Gf4LoweringCost {
            field_multiplications: 1,
            table_lookups: 1,
            lookup_table_bits: 32,
            binary_gate_depth: None,
            ..Gf4LoweringCost::default()
        },
    }
}

fn from_coefficients(constant: bool, alpha: bool) -> Gf4 {
    match (constant, alpha) {
        (false, false) => Gf4::ZERO,
        (true, false) => Gf4::ONE,
        (false, true) => Gf4::ALPHA,
        (true, true) => Gf4::ALPHA_PLUS_ONE,
    }
}

fn coefficient_matrix_depth(lowering: Gf4Lowering, inner_dimension: usize) -> Option<u64> {
    match lowering {
        Gf4Lowering::PackedLut16 => None,
        Gf4Lowering::CoefficientDirect | Gf4Lowering::CoefficientThreeProduct => {
            let mut depth = 3;
            for _ in 1..inner_dimension {
                depth += 1;
            }
            Some(depth)
        }
    }
}
