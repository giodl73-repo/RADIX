use squarebit::{DimBit, SquareByte, SquareGrid, SquareGridError};
use std::collections::HashSet;

fn cell(value: u128) -> DimBit<2> {
    DimBit::new(value).expect("test cell fits")
}

fn squarebyte(value: u8) -> SquareByte {
    SquareGrid::new([
        [
            cell(u128::from(value & 3)),
            cell(u128::from((value >> 2) & 3)),
        ],
        [
            cell(u128::from((value >> 4) & 3)),
            cell(u128::from((value >> 6) & 3)),
        ],
    ])
    .unwrap()
}

#[test]
fn squarebyte_has_exactly_eight_bits_and_256_states() {
    let mut states = HashSet::new();
    for value in u8::MIN..=u8::MAX {
        let grid = squarebyte(value);
        assert_eq!(grid.dimensions(), (2, 2));
        assert_eq!(grid.capacity_bits(), 8);
        states.insert(grid);
    }
    assert_eq!(states.len(), 256);
}

#[test]
fn planes_round_trip_without_serializing_the_grid() {
    let x = [[true, false, true], [false, true, false]];
    let y = [[false, true, true], [true, false, false]];
    let grid = SquareGrid::<3, 2>::from_planes(x, y).unwrap();
    assert_eq!(grid.x_plane(), x);
    assert_eq!(grid.y_plane(), y);
}

#[test]
fn rectangular_transpose_swaps_dimensions_and_is_an_involution() {
    let grid = SquareGrid::<3, 2>::new([[cell(0), cell(1), cell(2)], [cell(3), cell(2), cell(1)]])
        .unwrap();
    let transposed = grid.transpose();
    assert_eq!(transposed.dimensions(), (2, 3));
    assert_eq!(
        transposed.row_major(),
        [cell(0), cell(3), cell(1), cell(2), cell(2), cell(1)]
    );
    assert_eq!(transposed.transpose(), grid);
}

#[test]
fn rectangular_quarter_rotation_swaps_dimensions_and_has_an_inverse() {
    let grid = SquareGrid::<3, 2>::new([[cell(0), cell(1), cell(2)], [cell(3), cell(2), cell(1)]])
        .unwrap();
    let rotated = grid.rotate_grid_right();
    assert_eq!(rotated.dimensions(), (2, 3));
    assert_eq!(
        rotated.row_major(),
        [cell(3), cell(0), cell(2), cell(1), cell(1), cell(2)]
    );
    assert_eq!(rotated.rotate_grid_left(), grid);
}

#[test]
fn all_squarebyte_grid_symmetries_have_the_expected_orders() {
    for value in u8::MIN..=u8::MAX {
        let grid = squarebyte(value);
        assert_eq!(grid.transpose().transpose(), grid);
        assert_eq!(grid.reflect_rows().reflect_rows(), grid);
        assert_eq!(grid.reflect_columns().reflect_columns(), grid);
        assert_eq!(
            grid.rotate_grid_right()
                .rotate_grid_right()
                .rotate_grid_right()
                .rotate_grid_right(),
            grid
        );
        assert_eq!(grid.rotate_grid_right().rotate_grid_left(), grid);
    }
}

#[test]
fn local_cell_rotation_is_distinct_from_grid_rotation() {
    let grid = SquareGrid::<2, 2>::new([[cell(0), cell(0)], [cell(0), cell(1)]]).unwrap();
    assert_ne!(grid.rotate_cells_right(), grid.rotate_grid_right());
    assert_eq!(
        grid.rotate_both_right(),
        grid.rotate_cells_right().rotate_grid_right()
    );
}

#[test]
fn cell_and_grid_rotation_can_coincide_for_a_covariant_pattern() {
    let grid = SquareGrid::<2, 2>::new([[cell(0), cell(1)], [cell(2), cell(3)]]).unwrap();
    assert_eq!(grid.rotate_cells_right(), grid.rotate_grid_right());
}

#[test]
fn row_and_column_serializations_are_explicit_and_different() {
    let grid = SquareGrid::<3, 2>::new([[cell(0), cell(1), cell(2)], [cell(3), cell(2), cell(1)]])
        .unwrap();
    assert_eq!(
        grid.row_major(),
        [cell(0), cell(1), cell(2), cell(3), cell(2), cell(1)]
    );
    assert_eq!(
        grid.column_major(),
        [cell(0), cell(3), cell(1), cell(2), cell(2), cell(1)]
    );
}

#[test]
fn componentwise_boolean_operations_preserve_topology() {
    for left in 0_u8..16 {
        for right in 0_u8..16 {
            let a = squarebyte(left);
            let b = squarebyte(right);
            assert_eq!(a & b, b & a);
            assert_eq!(a | b, b | a);
            assert_eq!(a ^ b, b ^ a);
            assert_eq!(!!a, a);
        }
    }
}

#[test]
fn zero_dimensions_and_invalid_addresses_are_rejected() {
    assert!(matches!(
        SquareGrid::<0, 1>::new([[]]),
        Err(SquareGridError::UnsupportedDimensions { .. })
    ));
    let grid = squarebyte(0);
    assert!(matches!(
        grid.cell(2, 0),
        Err(SquareGridError::CellOutOfRange { .. })
    ));
    assert!(matches!(
        grid.with_cell(0, 2, cell(1)),
        Err(SquareGridError::CellOutOfRange { .. })
    ));
}
