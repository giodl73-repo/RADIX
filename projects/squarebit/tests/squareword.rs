use squarebit::{DimBit, SquareWord};

fn lane<const N: usize>(value: u128) -> DimBit<N> {
    DimBit::new(value).expect("test lane fits")
}

#[test]
fn cells_and_lanes_round_trip() {
    let word = SquareWord::<4>::new(0b1010, 0b1100).unwrap();
    let cells = word.cells();

    assert_eq!(cells.map(DimBit::value), [0, 1, 2, 3]);
    assert_eq!(SquareWord::from_cells(cells), Ok(word));
}

#[test]
fn carry_stays_on_the_selected_lane() {
    let word = SquareWord::<4>::new(0b1111, 0b0101).unwrap();
    let result = word.adc_x(lane(0), true);

    assert_eq!(result.word.x().value(), 0);
    assert_eq!(result.word.y().value(), 0b0101);
    assert!(result.carry_out);

    let result = word.adc_y(lane(0b1010), false);
    assert_eq!(result.word.x().value(), 0b1111);
    assert_eq!(result.word.y().value(), 0b1111);
    assert!(!result.carry_out);
}

#[test]
fn complement_plus_carry_is_wrapping_negation() {
    for value in 0..16 {
        let word = SquareWord::<4>::new(value, 7).unwrap();
        let negated = word.neg_x_wrapping();
        assert_eq!(negated.x().value(), value.wrapping_neg() & 0b1111);
        assert_eq!(negated.y(), word.y());
        assert_eq!(negated.neg_x_wrapping(), word);
    }
}

#[test]
fn multiplication_by_i_has_order_four() {
    for x in 0..16 {
        for y in 0..16 {
            let word = SquareWord::<4>::new(x, y).unwrap();
            let once = word.mul_i_wrapping();
            assert_eq!(once.x().value(), y.wrapping_neg() & 0b1111);
            assert_eq!(once.y().value(), x);
            assert_eq!(
                once.mul_i_wrapping().mul_i_wrapping().mul_i_wrapping(),
                word
            );
        }
    }
}

#[test]
fn direct_complex_multiplication_matches_familiar_example() {
    let left = SquareWord::<8>::new(3, 2).unwrap();
    let right = SquareWord::<8>::new(4, 5).unwrap();
    let product = left.cmul_wrapping(right);

    assert_eq!(product.x().value(), 2);
    assert_eq!(product.y().value(), 23);
}

#[test]
fn direct_and_gauss_complex_multiplication_are_exhaustively_equivalent() {
    for x1 in 0..8 {
        for y1 in 0..8 {
            for x2 in 0..8 {
                for y2 in 0..8 {
                    let left = SquareWord::<3>::new(x1, y1).unwrap();
                    let right = SquareWord::<3>::new(x2, y2).unwrap();
                    assert_eq!(left.cmul_wrapping(right), left.cmul_gauss_wrapping(right));
                }
            }
        }
    }
}

#[test]
fn complex_square_norm_and_accumulate_match_component_formulas() {
    let value = SquareWord::<8>::new(3, 2).unwrap();
    let square = value.csquare_wrapping();
    assert_eq!((square.x().value(), square.y().value()), (5, 12));
    assert_eq!(value.norm2_wrapping().value(), 13);

    let accumulator = SquareWord::<8>::new(10, 20).unwrap();
    let accumulated = accumulator.cmac_wrapping(value, SquareWord::new(4, 5).unwrap());
    assert_eq!((accumulated.x().value(), accumulated.y().value()), (12, 43));
}

#[test]
fn full_width_carry_is_reported() {
    let word = SquareWord::<128>::new(u128::MAX, 0).unwrap();
    let result = word.inc_x();
    assert_eq!(result.word.x().value(), 0);
    assert!(result.carry_out);
}
