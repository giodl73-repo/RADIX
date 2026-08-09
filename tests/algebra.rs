use squarebit::{gray_cycle, DimBit, DimBitError};

fn vertices<const N: usize>() -> Vec<DimBit<N>> {
    (0..(1_u128 << N))
        .map(|value| DimBit::new(value).expect("bounded test vertex must be valid"))
        .collect()
}

#[allow(
    clippy::eq_op,
    reason = "the XOR self-inverse law is the property under test"
)]
fn assert_componentwise_laws<const N: usize>() {
    let values = vertices::<N>();
    let zero = DimBit::<N>::new(0).unwrap();
    let one = !zero;

    for &a in &values {
        assert_eq!(a & one, a);
        assert_eq!(a | zero, a);
        assert_eq!(a ^ a, zero);
        assert_eq!(!!a, a);

        for &b in &values {
            assert_eq!(a & b, b & a);
            assert_eq!(a | b, b | a);
            assert_eq!(a ^ b, b ^ a);
            assert_eq!(!(a & b), !a | !b);
            assert_eq!(!(a | b), !a & !b);

            for &c in &values {
                assert_eq!((a & b) & c, a & (b & c));
                assert_eq!((a | b) | c, a | (b | c));
                assert_eq!((a ^ b) ^ c, a ^ (b ^ c));
                assert_eq!(a & (b | c), (a & b) | (a & c));
                assert_eq!(a & (b ^ c), (a & b) ^ (a & c));
            }
        }
    }
}

#[test]
fn componentwise_boolean_laws_hold() {
    assert_componentwise_laws::<1>();
    assert_componentwise_laws::<2>();
    assert_componentwise_laws::<3>();
}

#[test]
fn coordinate_and_integer_forms_round_trip() {
    let value = DimBit::<3>::from_coordinates([true, false, true]).unwrap();
    assert_eq!(value.value(), 5);
    assert_eq!(value.coordinates(), [true, false, true]);
    assert_eq!(value.to_string(), "101");
}

#[test]
fn independent_flips_commute_and_are_involutions() {
    let value = DimBit::<3>::new(0b010).unwrap();
    for axis in 0..3 {
        assert_eq!(value.flip(axis).unwrap().flip(axis).unwrap(), value);
    }
    assert_eq!(
        value.flip(0).unwrap().flip(2).unwrap(),
        value.flip(2).unwrap().flip(0).unwrap()
    );
}

#[test]
fn square_rotation_follows_the_edge_cycle() {
    let zero = DimBit::<2>::new(0).unwrap();
    let zero_prime = zero.rotate_right();
    let one_prime = zero_prime.rotate_right();
    let one = one_prime.rotate_right();

    assert_eq!(
        [
            zero.value(),
            zero_prime.value(),
            one_prime.value(),
            one.value()
        ],
        [0, 2, 3, 1]
    );
    assert_eq!(one.rotate_right(), zero);
    assert_eq!(zero.rotate_left(), one);
}

#[test]
fn controlled_flip_is_reversible_and_preserves_control() {
    for value in vertices::<2>() {
        let transformed = value.controlled_flip(0, 1).unwrap();
        assert_eq!(transformed.controlled_flip(0, 1).unwrap(), value);
        assert_eq!(transformed.coordinate(0), value.coordinate(0));
    }
}

fn assert_gray_cycle<const N: usize>() {
    let cycle = gray_cycle::<N>().unwrap();
    assert_eq!(cycle.len(), 1 << N);

    let mut unique = cycle.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), cycle.len());

    for index in 0..cycle.len() {
        let next = (index + 1) % cycle.len();
        assert_eq!(cycle[index].hamming_distance(cycle[next]), 1);
    }
}

#[test]
fn gray_cycles_use_only_hypercube_edges() {
    assert_gray_cycle::<1>();
    assert_gray_cycle::<2>();
    assert_gray_cycle::<3>();
    assert_gray_cycle::<4>();
    assert_gray_cycle::<5>();
    assert_gray_cycle::<6>();
}

#[test]
fn invalid_construction_and_axes_are_rejected() {
    assert!(matches!(
        DimBit::<0>::new(0),
        Err(DimBitError::UnsupportedDimensions { .. })
    ));
    assert!(matches!(
        DimBit::<2>::new(4),
        Err(DimBitError::ValueOutOfRange { .. })
    ));

    let value = DimBit::<2>::new(0).unwrap();
    assert!(matches!(
        value.flip(2),
        Err(DimBitError::AxisOutOfRange { .. })
    ));
    assert!(matches!(
        value.controlled_flip(0, 0),
        Err(DimBitError::ControlEqualsTarget { .. })
    ));
    assert_eq!(value.permute([0, 0]), Err(DimBitError::InvalidPermutation));
}
