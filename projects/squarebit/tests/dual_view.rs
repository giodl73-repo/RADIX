use squarebit::{
    trace_dual_view_program, DimBit, DualViewError, DualViewPolicy, StateMatrix,
    StateViewObservation, StateViewOperation,
};

fn state<const DIMENSIONS: usize>(value: u128) -> DimBit<DIMENSIONS> {
    DimBit::new(value).expect("test state fits")
}

fn matrix_from_packed<const ITEMS: usize, const DIMENSIONS: usize>(
    packed: u128,
) -> StateMatrix<ITEMS, DIMENSIONS> {
    let row_mask = (1_u128 << DIMENSIONS) - 1;
    StateMatrix::new(std::array::from_fn(|item| {
        state((packed >> (item * DIMENSIONS)) & row_mask)
    }))
    .unwrap()
}

fn complete_two_by_two_operations() -> Vec<StateViewOperation<2>> {
    let mut operations = vec![
        StateViewOperation::ReadRow { item: 0 },
        StateViewOperation::ReadRow { item: 1 },
        StateViewOperation::ReadPlane { dimension: 0 },
        StateViewOperation::ReadPlane { dimension: 1 },
    ];
    for item in 0..2 {
        for value in 0..4 {
            operations.push(StateViewOperation::ReplaceRow {
                item,
                value: state(value),
            });
        }
    }
    for dimension in 0..2 {
        for item_mask in 0..4 {
            operations.push(StateViewOperation::ReplacePlane {
                dimension,
                item_mask,
            });
        }
    }
    operations
}

fn oracle<const ITEMS: usize, const DIMENSIONS: usize>(
    input: StateMatrix<ITEMS, DIMENSIONS>,
    operations: &[StateViewOperation<DIMENSIONS>],
) -> (
    StateMatrix<ITEMS, DIMENSIONS>,
    Vec<StateViewObservation<DIMENSIONS>>,
) {
    let mut cells = input.scalar_table();
    let mut observations = Vec::new();
    for operation in operations {
        match *operation {
            StateViewOperation::ReadRow { item } => {
                observations.push(StateViewObservation::Row {
                    item,
                    value: DimBit::from_coordinates(cells[item]).unwrap(),
                });
            }
            StateViewOperation::ReadPlane { dimension } => {
                let item_mask = (0..ITEMS).fold(0_u128, |mask, item| {
                    mask | (u128::from(cells[item][dimension]) << item)
                });
                observations.push(StateViewObservation::Plane {
                    dimension,
                    item_mask,
                });
            }
            StateViewOperation::ReplaceRow { item, value } => {
                cells[item] = value.coordinates();
            }
            StateViewOperation::ReplacePlane {
                dimension,
                item_mask,
            } => {
                for (item, row) in cells.iter_mut().enumerate() {
                    row[dimension] = item_mask & (1_u128 << item) != 0;
                }
            }
        }
    }
    (StateMatrix::from_scalar_table(cells).unwrap(), observations)
}

#[test]
fn every_two_operation_program_agrees_for_all_two_by_two_states() {
    let operations = complete_two_by_two_operations();
    for packed in 0_u128..16 {
        let input = matrix_from_packed::<2, 2>(packed);
        for first in operations.iter().copied() {
            for second in operations.iter().copied() {
                let program = [first, second];
                let expected = oracle(input, &program);
                for policy in DualViewPolicy::ALL {
                    let trace = trace_dual_view_program(input, &program, policy).unwrap();
                    assert_eq!((trace.state, trace.observations), expected);
                    assert_eq!(trace.cost.validated_operations, 2);
                    assert!(trace.setup_conversion_excluded);
                    assert!(trace.result_conversion_excluded);
                    assert!(trace.verification_checks_excluded);
                    assert_eq!(
                        trace.eager_coherence_checks,
                        if policy == DualViewPolicy::EagerDual {
                            2
                        } else {
                            0
                        }
                    );
                }
            }
        }
    }
}

#[test]
fn invalid_late_operation_rejects_the_complete_program() {
    let input = StateMatrix::<2, 2>::new([state(1), state(2)]).unwrap();
    let invalid_item = [
        StateViewOperation::ReadRow { item: 0 },
        StateViewOperation::ReplaceRow {
            item: 2,
            value: state(3),
        },
    ];
    let invalid_dimension = [
        StateViewOperation::ReplaceRow {
            item: 0,
            value: state(0),
        },
        StateViewOperation::ReadPlane { dimension: 2 },
    ];
    let invalid_mask = [
        StateViewOperation::ReadPlane { dimension: 0 },
        StateViewOperation::ReplacePlane {
            dimension: 1,
            item_mask: 0b100,
        },
    ];

    for policy in DualViewPolicy::ALL {
        assert!(matches!(
            trace_dual_view_program(input, &invalid_item, policy),
            Err(DualViewError::ItemOutOfRange { operation: 1, .. })
        ));
        assert!(matches!(
            trace_dual_view_program(input, &invalid_dimension, policy),
            Err(DualViewError::DimensionOutOfRange { operation: 1, .. })
        ));
        assert!(matches!(
            trace_dual_view_program(input, &invalid_mask, policy),
            Err(DualViewError::ItemMaskOutOfRange { operation: 1, .. })
        ));
    }
}

#[test]
fn packed_plane_item_bound_is_checked_before_execution() {
    let input = StateMatrix::<129, 2>::new(std::array::from_fn(|_| state(0))).unwrap();
    for policy in DualViewPolicy::ALL {
        assert_eq!(
            trace_dual_view_program(input, &[StateViewOperation::ReadRow { item: 0 }], policy),
            Err(DualViewError::ItemLimit {
                items: 129,
                maximum: 128
            })
        );
    }
}

#[test]
fn pure_reads_expose_opposite_orientation_reconstruction() {
    let input = StateMatrix::<4, 3>::new([state(1), state(2), state(4), state(7)]).unwrap();

    let row_program = [StateViewOperation::ReadRow { item: 2 }];
    let row_only = trace_dual_view_program(input, &row_program, DualViewPolicy::RowOnly).unwrap();
    let plane_only =
        trace_dual_view_program(input, &row_program, DualViewPolicy::PlaneOnly).unwrap();
    let eager = trace_dual_view_program(input, &row_program, DualViewPolicy::EagerDual).unwrap();
    assert_eq!(row_only.cost.row_reads, 1);
    assert_eq!(plane_only.cost.plane_word_reads, 3);
    assert_eq!(plane_only.cost.cell_bit_extractions, 3);
    assert_eq!(eager.cost.row_reads, 1);

    let plane_program = [StateViewOperation::ReadPlane { dimension: 1 }];
    let row_only = trace_dual_view_program(input, &plane_program, DualViewPolicy::RowOnly).unwrap();
    let plane_only =
        trace_dual_view_program(input, &plane_program, DualViewPolicy::PlaneOnly).unwrap();
    let eager = trace_dual_view_program(input, &plane_program, DualViewPolicy::EagerDual).unwrap();
    assert_eq!(row_only.cost.row_reads, 4);
    assert_eq!(row_only.cost.cell_bit_extractions, 4);
    assert_eq!(plane_only.cost.plane_word_reads, 1);
    assert_eq!(eager.cost.plane_word_reads, 1);
}

#[test]
fn eager_storage_and_changed_counterpart_writes_are_visible() {
    let input = StateMatrix::<4, 3>::new([state(0), state(0), state(0), state(0)]).unwrap();
    let row_write = [StateViewOperation::ReplaceRow {
        item: 1,
        value: state(0b101),
    }];
    let row_only = trace_dual_view_program(input, &row_write, DualViewPolicy::RowOnly).unwrap();
    let plane_only = trace_dual_view_program(input, &row_write, DualViewPolicy::PlaneOnly).unwrap();
    let eager = trace_dual_view_program(input, &row_write, DualViewPolicy::EagerDual).unwrap();
    assert_eq!(row_only.cost.stored_representation_bits, 12);
    assert_eq!(plane_only.cost.stored_representation_bits, 12);
    assert_eq!(eager.cost.stored_representation_bits, 24);
    assert_eq!(row_only.cost.row_writes, 1);
    assert_eq!(plane_only.cost.plane_word_writes, 3);
    assert_eq!(eager.cost.row_writes, 1);
    assert_eq!(eager.cost.plane_word_writes, 2);
    assert_eq!(eager.cost.changed_counterparts, 2);

    let plane_write = [StateViewOperation::ReplacePlane {
        dimension: 1,
        item_mask: 0b1010,
    }];
    let eager = trace_dual_view_program(input, &plane_write, DualViewPolicy::EagerDual).unwrap();
    assert_eq!(eager.cost.plane_word_writes, 1);
    assert_eq!(eager.cost.row_writes, 2);
    assert_eq!(eager.cost.changed_counterparts, 2);
}

#[test]
fn mixed_program_retains_observation_order_and_input_value() {
    let input = StateMatrix::<3, 3>::new([state(1), state(2), state(4)]).unwrap();
    let before = input;
    let program = [
        StateViewOperation::ReadRow { item: 0 },
        StateViewOperation::ReplacePlane {
            dimension: 0,
            item_mask: 0b110,
        },
        StateViewOperation::ReadPlane { dimension: 0 },
        StateViewOperation::ReplaceRow {
            item: 2,
            value: state(0b111),
        },
        StateViewOperation::ReadRow { item: 2 },
    ];
    let expected = oracle(input, &program);
    for policy in DualViewPolicy::ALL {
        let trace = trace_dual_view_program(input, &program, policy).unwrap();
        assert_eq!((trace.state, trace.observations), expected);
    }
    assert_eq!(input, before);
}
