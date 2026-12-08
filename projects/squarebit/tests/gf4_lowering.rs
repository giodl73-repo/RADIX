use squarebit::{
    trace_gf4_matrix_multiply, trace_gf4_multiply, Gf4, Gf4Lowering, Gf4LoweringCost, Gf4Matrix,
};

const LOWERINGS: [Gf4Lowering; 3] = [
    Gf4Lowering::CoefficientDirect,
    Gf4Lowering::CoefficientThreeProduct,
    Gf4Lowering::PackedLut16,
];

fn matrix<const C: usize, const R: usize>(entries: [[Gf4; C]; R]) -> Gf4Matrix<C, R> {
    Gf4Matrix::new(entries).unwrap()
}

#[test]
fn every_scalar_lowering_matches_the_field_oracle() {
    for left in Gf4::ELEMENTS {
        for right in Gf4::ELEMENTS {
            for lowering in LOWERINGS {
                assert_eq!(
                    trace_gf4_multiply(left, right, lowering).value,
                    left * right
                );
            }
        }
    }
}

#[test]
fn scalar_cost_vectors_preserve_the_pareto_trade() {
    let direct = trace_gf4_multiply(
        Gf4::ALPHA,
        Gf4::ALPHA_PLUS_ONE,
        Gf4Lowering::CoefficientDirect,
    );
    assert_eq!(direct.value, Gf4::ONE);
    assert_eq!(
        direct.cost,
        Gf4LoweringCost {
            field_multiplications: 1,
            coefficient_ands: 4,
            coefficient_xors: 3,
            binary_gate_depth: Some(3),
            ..Gf4LoweringCost::default()
        }
    );

    let three = trace_gf4_multiply(
        Gf4::ALPHA,
        Gf4::ALPHA_PLUS_ONE,
        Gf4Lowering::CoefficientThreeProduct,
    );
    assert_eq!(three.value, direct.value);
    assert_eq!(three.cost.coefficient_ands, 3);
    assert_eq!(three.cost.coefficient_xors, 4);
    assert_eq!(three.cost.binary_gate_depth, Some(3));
}

#[test]
fn lookup_cost_is_not_presented_as_boolean_gate_depth() {
    let lookup = trace_gf4_multiply(Gf4::ALPHA, Gf4::ALPHA, Gf4Lowering::PackedLut16);
    assert_eq!(lookup.value, Gf4::ALPHA_PLUS_ONE);
    assert_eq!(lookup.cost.table_lookups, 1);
    assert_eq!(lookup.cost.lookup_table_bits, 32);
    assert_eq!(lookup.cost.binary_gate_depth, None);
    assert_eq!(lookup.cost.coefficient_ands, 0);
    assert_eq!(lookup.cost.coefficient_xors, 0);
}

#[test]
fn rectangular_matrix_traces_match_the_reference_result() {
    let left = matrix([
        [Gf4::ONE, Gf4::ALPHA, Gf4::ALPHA_PLUS_ONE],
        [Gf4::ALPHA, Gf4::ONE, Gf4::ZERO],
    ]);
    let right = matrix([
        [Gf4::ONE, Gf4::ALPHA],
        [Gf4::ALPHA_PLUS_ONE, Gf4::ONE],
        [Gf4::ALPHA, Gf4::ALPHA_PLUS_ONE],
    ]);
    let expected = left.multiply(&right);
    for lowering in LOWERINGS {
        assert_eq!(
            trace_gf4_matrix_multiply(&left, &right, lowering).value,
            expected
        );
    }
}

#[test]
fn rectangular_matrix_costs_match_the_frozen_loop() {
    let left = matrix([[Gf4::ONE; 3]; 2]);
    let right = matrix([[Gf4::ONE; 2]; 3]);

    let direct = trace_gf4_matrix_multiply(&left, &right, Gf4Lowering::CoefficientDirect).cost;
    assert_eq!(direct.field_multiplications, 12);
    assert_eq!(direct.field_additions, 8);
    assert_eq!(direct.symbol_loads, 24);
    assert_eq!(direct.symbol_stores, 4);
    assert_eq!(direct.coefficient_ands, 48);
    assert_eq!(direct.coefficient_xors, 52);
    assert_eq!(direct.binary_gate_depth, Some(5));

    let three = trace_gf4_matrix_multiply(&left, &right, Gf4Lowering::CoefficientThreeProduct).cost;
    assert_eq!(three.field_multiplications, 12);
    assert_eq!(three.field_additions, 8);
    assert_eq!(three.coefficient_ands, 36);
    assert_eq!(three.coefficient_xors, 64);
    assert_eq!(three.binary_gate_depth, Some(5));

    let lookup = trace_gf4_matrix_multiply(&left, &right, Gf4Lowering::PackedLut16).cost;
    assert_eq!(lookup.field_multiplications, 12);
    assert_eq!(lookup.field_additions, 8);
    assert_eq!(lookup.table_lookups, 12);
    assert_eq!(lookup.packed_xors, 8);
    assert_eq!(lookup.lookup_table_bits, 32);
    assert_eq!(lookup.binary_gate_depth, None);
}

#[test]
fn every_pair_of_two_by_two_matrices_agrees_across_lowerings() {
    for left_code in 0_u8..=u8::MAX {
        let left = decode_square_matrix(left_code);
        for right_code in 0_u8..=u8::MAX {
            let right = decode_square_matrix(right_code);
            let expected = left.multiply(&right);
            for lowering in LOWERINGS {
                assert_eq!(
                    trace_gf4_matrix_multiply(&left, &right, lowering).value,
                    expected,
                    "left={left_code}, right={right_code}, lowering={lowering:?}"
                );
            }
        }
    }
}

fn decode_square_matrix(mut code: u8) -> Gf4Matrix<2, 2> {
    let mut entries = [[Gf4::ZERO; 2]; 2];
    for row in &mut entries {
        for value in row {
            *value = Gf4::ELEMENTS[usize::from(code & 0b11)];
            code >>= 2;
        }
    }
    matrix(entries)
}
