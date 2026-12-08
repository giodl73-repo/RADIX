use squarebit::{
    is_gf4_rref, rref_gf4, rref_packed_gf4, rref_squaregrid_gf4, Gf4, Gf4EliminationBackend,
    Gf4EliminationError, Gf4Matrix,
};

fn matrix<const C: usize, const R: usize>(entries: [[Gf4; C]; R]) -> Gf4Matrix<C, R> {
    Gf4Matrix::new(entries).unwrap()
}

#[test]
fn known_matrix_reduces_to_canonical_form() {
    let input = matrix([
        [Gf4::ALPHA, Gf4::ONE, Gf4::ALPHA_PLUS_ONE],
        [Gf4::ONE, Gf4::ALPHA, Gf4::ZERO],
    ]);
    let result = rref_gf4(&input);
    assert_eq!(result.backend, Gf4EliminationBackend::TypedField);
    assert_eq!(result.rank, 2);
    assert_eq!(result.pivot_columns, [0, 1]);
    assert_eq!(
        result.rref,
        matrix([
            [Gf4::ONE, Gf4::ZERO, Gf4::ALPHA_PLUS_ONE],
            [Gf4::ZERO, Gf4::ONE, Gf4::ALPHA],
        ])
    );
    assert!(is_gf4_rref(&result.rref));
}

#[test]
fn zero_singular_identity_and_row_swap_cases_are_canonical() {
    let fixtures = [
        matrix([[Gf4::ZERO; 3]; 2]),
        matrix([
            [Gf4::ONE, Gf4::ALPHA, Gf4::ZERO],
            [Gf4::ALPHA, Gf4::ALPHA_PLUS_ONE, Gf4::ZERO],
        ]),
        matrix([
            [Gf4::ONE, Gf4::ZERO, Gf4::ZERO],
            [Gf4::ZERO, Gf4::ONE, Gf4::ZERO],
        ]),
        matrix([
            [Gf4::ZERO, Gf4::ONE, Gf4::ALPHA],
            [Gf4::ONE, Gf4::ZERO, Gf4::ONE],
        ]),
    ];
    for fixture in fixtures {
        let result = rref_gf4(&fixture);
        assert!(is_gf4_rref(&result.rref));
        assert_eq!(result.rank, result.pivot_columns.len());
        let second = rref_gf4(&result.rref);
        assert_eq!(second.rref, result.rref);
        assert_eq!(second.pivot_columns, result.pivot_columns);
    }
}

#[test]
fn packed_input_rejects_invalid_states_before_table_access() {
    assert_eq!(
        rref_packed_gf4([[0, 1], [2, 4]]),
        Err(Gf4EliminationError::InvalidPackedValue {
            row: 1,
            column: 1,
            value: 4,
        })
    );
    assert!(matches!(
        rref_packed_gf4::<0, 1>([[]]),
        Err(Gf4EliminationError::UnsupportedDimensions { .. })
    ));
}

#[test]
fn nonzero_xy_inverse_is_one_xor_in_the_trace() {
    let input = matrix([[Gf4::ALPHA]]);
    let grid = input.to_square_grid().unwrap();
    let xy = rref_squaregrid_gf4(grid);
    assert_eq!(xy.rref, Gf4Matrix::<1, 1>::identity().unwrap());
    assert_eq!(xy.cost.field_inversions, 1);
    assert_eq!(xy.cost.field_multiplications, 1);
    assert_eq!(xy.cost.coefficient_ands, 3);
    assert_eq!(xy.cost.coefficient_xors, 5);

    let packed = rref_packed_gf4([[Gf4::ALPHA.value()]]).unwrap();
    assert_eq!(packed.rref, xy.rref);
    assert_eq!(packed.cost.table_lookups, 2);
    assert_eq!(packed.cost.lookup_table_bits, 40);
}

#[test]
fn all_4096_two_by_three_matrices_agree_and_are_idempotent() {
    for code in 0_u16..4096 {
        let packed_input = decode_packed(code);
        let typed_input = matrix(packed_input.map(|row| row.map(|value| Gf4::new(value).unwrap())));
        let grid = typed_input.to_square_grid().unwrap();

        let typed = rref_gf4(&typed_input);
        let packed = rref_packed_gf4(packed_input).unwrap();
        let xy = rref_squaregrid_gf4(grid);

        assert_eq!(packed.rref, typed.rref, "packed code={code}");
        assert_eq!(xy.rref, typed.rref, "xy code={code}");
        assert_eq!(packed.rank, typed.rank, "packed rank code={code}");
        assert_eq!(xy.rank, typed.rank, "xy rank code={code}");
        assert_eq!(packed.pivot_columns, typed.pivot_columns);
        assert_eq!(xy.pivot_columns, typed.pivot_columns);
        assert_control_flow_equal(&typed.cost, &packed.cost);
        assert_control_flow_equal(&typed.cost, &xy.cost);
        assert!(is_gf4_rref(&typed.rref), "code={code}");

        let second = rref_gf4(&typed.rref);
        assert_eq!(second.rref, typed.rref, "idempotence code={code}");
    }
}

fn decode_packed(mut code: u16) -> [[u8; 3]; 2] {
    let mut entries = [[0_u8; 3]; 2];
    for row in &mut entries {
        for value in row {
            *value = (code & 0b11) as u8;
            code >>= 2;
        }
    }
    entries
}

fn assert_control_flow_equal(
    left: &squarebit::Gf4EliminationCost,
    right: &squarebit::Gf4EliminationCost,
) {
    assert_eq!(left.pivot_searches, right.pivot_searches);
    assert_eq!(left.zero_tests, right.zero_tests);
    assert_eq!(left.row_swaps, right.row_swaps);
    assert_eq!(left.field_inversions, right.field_inversions);
    assert_eq!(left.field_multiplications, right.field_multiplications);
    assert_eq!(left.field_additions, right.field_additions);
    assert_eq!(left.symbol_reads, right.symbol_reads);
    assert_eq!(left.symbol_writes, right.symbol_writes);
}
