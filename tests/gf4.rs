use squarebit::{DimBit, Gf4, Gf4Error, Gf4Matrix, Gf4MatrixError, SquareGrid};

fn matrix<const C: usize, const R: usize>(entries: [[Gf4; C]; R]) -> Gf4Matrix<C, R> {
    Gf4Matrix::new(entries).unwrap()
}

#[test]
fn representation_matches_squarebit_coordinates() {
    for value in Gf4::ELEMENTS {
        let squarebit = DimBit::<2>::from(value);
        assert_eq!(
            squarebit.to_string(),
            ["00", "10", "01", "11"][value.value() as usize]
        );
        assert_eq!(Gf4::from(squarebit), value);
    }
    assert_eq!(Gf4::new(4), Err(Gf4Error::ValueOutOfRange { value: 4 }));
}

#[test]
fn multiplication_table_matches_polynomial_basis() {
    let expected = [[0, 0, 0, 0], [0, 1, 2, 3], [0, 2, 3, 1], [0, 3, 1, 2]];
    for (left, row) in expected.into_iter().enumerate() {
        for (right, product) in row.into_iter().enumerate() {
            assert_eq!(
                Gf4::ELEMENTS[left] * Gf4::ELEMENTS[right],
                Gf4::ELEMENTS[product]
            );
        }
    }
}

#[test]
fn all_field_laws_hold_exhaustively() {
    for a in Gf4::ELEMENTS {
        assert_eq!(a + Gf4::ZERO, a);
        assert_eq!(a * Gf4::ONE, a);
        assert_eq!(a + a, Gf4::ZERO);
        assert_eq!(a - a, Gf4::ZERO);
        assert_eq!(a.pow(0), Gf4::ONE);
        assert_eq!(a.pow(1), a);
        if a == Gf4::ZERO {
            assert_eq!(a.inverse(), None);
        } else {
            assert_eq!(a * a.inverse().unwrap(), Gf4::ONE);
            assert_eq!(a.pow(3), Gf4::ONE);
        }

        for b in Gf4::ELEMENTS {
            assert_eq!(a + b, b + a);
            assert_eq!(a * b, b * a);
            assert!(Gf4::ELEMENTS.contains(&(a + b)));
            assert!(Gf4::ELEMENTS.contains(&(a * b)));

            for c in Gf4::ELEMENTS {
                assert_eq!((a + b) + c, a + (b + c));
                assert_eq!((a * b) * c, a * (b * c));
                assert_eq!(a * (b + c), a * b + a * c);
            }
        }
    }
}

#[test]
fn division_uses_nonzero_inverses() {
    assert_eq!(Gf4::ALPHA.inverse(), Some(Gf4::ALPHA_PLUS_ONE));
    assert_eq!(Gf4::ALPHA_PLUS_ONE.inverse(), Some(Gf4::ALPHA));
    for numerator in Gf4::ELEMENTS {
        for denominator in Gf4::ELEMENTS.into_iter().skip(1) {
            let quotient = numerator.divide(denominator).unwrap();
            assert_eq!(quotient * denominator, numerator);
        }
        assert_eq!(numerator.divide(Gf4::ZERO), Err(Gf4Error::DivisionByZero));
    }
}

#[test]
fn matrix_shapes_transpose_and_addresses_are_explicit() {
    let value = matrix([
        [Gf4::ONE, Gf4::ALPHA, Gf4::ALPHA_PLUS_ONE],
        [Gf4::ZERO, Gf4::ONE, Gf4::ALPHA],
    ]);
    assert_eq!(value.dimensions(), (3, 2));
    assert_eq!(value.entry(0, 2).unwrap(), Gf4::ALPHA_PLUS_ONE);
    assert_eq!(value.transpose().dimensions(), (2, 3));
    assert_eq!(value.transpose().entry(2, 0).unwrap(), Gf4::ALPHA_PLUS_ONE);
    assert_eq!(
        value.entry(2, 0),
        Err(Gf4MatrixError::EntryOutOfRange {
            row: 2,
            column: 0,
            columns: 3,
            rows: 2,
        })
    );
    assert!(matches!(
        Gf4Matrix::<0, 1>::new([[]]),
        Err(Gf4MatrixError::UnsupportedDimensions { .. })
    ));
}

#[test]
fn matrix_addition_and_identity_laws_hold() {
    let value = matrix([[Gf4::ONE, Gf4::ALPHA], [Gf4::ALPHA_PLUS_ONE, Gf4::ONE]]);
    let zero = matrix([[Gf4::ZERO; 2]; 2]);
    let identity = Gf4Matrix::<2, 2>::identity().unwrap();
    assert_eq!(value + zero, value);
    assert_eq!(value + value, zero);
    assert_eq!(value.multiply(&identity), value);
    assert_eq!(identity.multiply(&value), value);
}

#[test]
fn rectangular_matrix_product_matches_hand_fixture() {
    let left = matrix([
        [Gf4::ONE, Gf4::ALPHA, Gf4::ALPHA_PLUS_ONE],
        [Gf4::ALPHA, Gf4::ONE, Gf4::ZERO],
    ]);
    let right = matrix([
        [Gf4::ONE, Gf4::ALPHA],
        [Gf4::ALPHA_PLUS_ONE, Gf4::ONE],
        [Gf4::ALPHA, Gf4::ALPHA_PLUS_ONE],
    ]);
    assert_eq!(
        left.multiply(&right),
        matrix([[Gf4::ONE, Gf4::ALPHA], [Gf4::ONE, Gf4::ALPHA],])
    );
}

#[test]
fn matrix_vector_matches_single_column_matrix_product() {
    let left = matrix([[Gf4::ONE, Gf4::ALPHA], [Gf4::ALPHA_PLUS_ONE, Gf4::ONE]]);
    let vector = [Gf4::ALPHA, Gf4::ALPHA_PLUS_ONE];
    let column = matrix([[vector[0]], [vector[1]]]);
    let product = left.multiply(&column);
    assert_eq!(
        left.multiply_vector(vector),
        [Gf4::ALPHA_PLUS_ONE, Gf4::ALPHA]
    );
    assert_eq!(product.entries(), &[[Gf4::ALPHA_PLUS_ONE], [Gf4::ALPHA]]);
}

#[test]
fn squaregrid_conversion_is_exact_and_topology_preserving() {
    let original = matrix([[Gf4::ZERO, Gf4::ONE], [Gf4::ALPHA, Gf4::ALPHA_PLUS_ONE]]);
    let grid: SquareGrid<2, 2> = original.to_square_grid().unwrap();
    assert_eq!(grid.x_plane(), [[false, true], [false, true]]);
    assert_eq!(grid.y_plane(), [[false, false], [true, true]]);
    assert_eq!(Gf4Matrix::from_square_grid(grid), original);
}

#[test]
fn transpose_reverses_matrix_product_order() {
    let left = matrix([
        [Gf4::ONE, Gf4::ALPHA, Gf4::ZERO],
        [Gf4::ALPHA_PLUS_ONE, Gf4::ONE, Gf4::ALPHA],
    ]);
    let right = matrix([
        [Gf4::ONE, Gf4::ALPHA_PLUS_ONE],
        [Gf4::ALPHA, Gf4::ONE],
        [Gf4::ONE, Gf4::ZERO],
    ]);
    assert_eq!(
        left.multiply(&right).transpose(),
        right.transpose().multiply(&left.transpose())
    );
}
