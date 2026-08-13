use squarebit::{
    binary_search, insertion_sort, linear_search, radix_sort_u16, DimBit, RadixModel, SymbolStorage,
};

const STORAGES: [SymbolStorage; 3] = [
    SymbolStorage::SeparateBinary,
    SymbolStorage::PackedBinary,
    SymbolStorage::IdealSquarebit,
];

const RADIX_MODELS: [RadixModel; 4] = [
    RadixModel::BinaryRadix2,
    RadixModel::PackedRadix4,
    RadixModel::IdealSquarebitRadix4,
    RadixModel::PackedRadix16,
];

fn symbols(values: &[u128]) -> Vec<DimBit<2>> {
    values
        .iter()
        .map(|&value| DimBit::new(value).expect("fixture symbol fits"))
        .collect()
}

#[test]
fn search_models_return_identical_results() {
    let values = symbols(&[0, 0, 1, 1, 2, 2]);
    for target in 0..4 {
        let target = DimBit::new(target).unwrap();
        let expected_linear = values.iter().position(|&value| value == target);
        for storage in STORAGES {
            assert_eq!(
                linear_search(&values, target, storage).index,
                expected_linear
            );
            assert!(
                matches!(
                    binary_search(&values, target, storage).index,
                    Some(index) if values[index] == target
                ) || expected_linear.is_none()
            );
        }
    }
}

#[test]
fn packed_and_ideal_squarebit_search_tie_except_for_cell_type() {
    let values = symbols(&[0, 0, 1, 1, 2, 2]);
    let target = DimBit::new(3).unwrap();
    let packed = linear_search(&values, target, SymbolStorage::PackedBinary).cost;
    let squarebit = linear_search(&values, target, SymbolStorage::IdealSquarebit).cost;

    assert_eq!(packed.probes, squarebit.probes);
    assert_eq!(packed.comparisons, squarebit.comparisons);
    assert_eq!(packed.loads, squarebit.loads);
    assert_eq!(packed.logical_bits_read, squarebit.logical_bits_read);
    assert_eq!(
        packed.binary_cells_addressed,
        2 * squarebit.square_cells_addressed
    );
    assert_eq!(packed.square_cells_addressed, 0);
    assert_eq!(squarebit.binary_cells_addressed, 0);
}

#[test]
fn binary_search_reduces_probes_independently_of_representation() {
    let mut values = vec![DimBit::<2>::new(0).unwrap(); 96];
    values[32..64].fill(DimBit::new(1).unwrap());
    values[64..].fill(DimBit::new(2).unwrap());
    let target = DimBit::new(3).unwrap();

    for storage in STORAGES {
        let linear = linear_search(&values, target, storage);
        let binary = binary_search(&values, target, storage);
        assert_eq!(linear.index, None);
        assert_eq!(binary.index, None);
        assert!(binary.cost.probes < linear.cost.probes);
    }
}

#[test]
fn insertion_sort_is_exhaustively_correct_for_length_five() {
    for encoded in 0_u16..(1 << 10) {
        let mut code = encoded;
        let mut input = [DimBit::<2>::new(0).unwrap(); 5];
        for value in &mut input {
            *value = DimBit::new(u128::from(code & 3)).unwrap();
            code >>= 2;
        }
        let mut expected = input;
        expected.sort();

        for storage in STORAGES {
            let mut actual = input;
            let _ = insertion_sort(&mut actual, storage);
            assert_eq!(actual, expected);
        }
    }
}

#[test]
fn comparison_sort_does_not_change_logical_work_by_storage() {
    let input = symbols(&[3, 0, 2, 1, 3, 1, 0, 2]);
    let mut packed_values = input.clone();
    let mut square_values = input;
    let packed = insertion_sort(&mut packed_values, SymbolStorage::PackedBinary);
    let squarebit = insertion_sort(&mut square_values, SymbolStorage::IdealSquarebit);

    assert_eq!(packed_values, square_values);
    assert_eq!(packed.comparisons, squarebit.comparisons);
    assert_eq!(packed.record_reads, squarebit.record_reads);
    assert_eq!(packed.record_writes, squarebit.record_writes);
    assert_eq!(packed.loads, squarebit.loads);
}

#[test]
fn all_radix_models_match_the_standard_sort_oracle() {
    let input: Vec<u16> = (0_u16..1_024)
        .map(|value| value.wrapping_mul(4051).wrapping_add(7919))
        .collect();
    let mut expected = input.clone();
    expected.sort_unstable();

    for model in RADIX_MODELS {
        let mut actual = input.clone();
        let _ = radix_sort_u16(&mut actual, model);
        assert_eq!(actual, expected);
    }
}

#[test]
fn radix_four_ties_squarebit_and_radix_sixteen_is_a_stronger_control() {
    let input: Vec<u16> = (0_u16..256)
        .map(|value| value.wrapping_mul(251).wrapping_add(17))
        .collect();
    let mut binary_values = input.clone();
    let mut packed_values = input.clone();
    let mut square_values = input.clone();
    let mut radix16_values = input;

    let binary = radix_sort_u16(&mut binary_values, RadixModel::BinaryRadix2);
    let packed = radix_sort_u16(&mut packed_values, RadixModel::PackedRadix4);
    let squarebit = radix_sort_u16(&mut square_values, RadixModel::IdealSquarebitRadix4);
    let radix16 = radix_sort_u16(&mut radix16_values, RadixModel::PackedRadix16);

    assert_eq!(
        (
            binary.passes,
            packed.passes,
            squarebit.passes,
            radix16.passes
        ),
        (16, 8, 8, 4)
    );
    assert_eq!(packed.record_reads, squarebit.record_reads);
    assert_eq!(packed.record_writes, squarebit.record_writes);
    assert_eq!(packed.digit_reads, squarebit.digit_reads);
    assert_eq!(packed.loads, squarebit.loads);
    assert_eq!(
        packed.binary_cells_addressed,
        2 * squarebit.square_cells_addressed
    );
    assert!(radix16.record_writes < squarebit.record_writes);
    assert!(radix16.peak_auxiliary_units > squarebit.peak_auxiliary_units);
}
