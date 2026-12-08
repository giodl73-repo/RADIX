use squarebit::{
    trace_dual_view_program, trace_lazy_view_program, DimBit, DualViewError, DualViewPolicy,
    LazyViewPolicy, StateMatrix, StateViewObservation, StateViewOperation,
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

fn operations() -> Vec<StateViewOperation<2>> {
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

#[test]
fn every_lazy_two_operation_program_matches_eager_for_all_two_by_two_states() {
    let operations = operations();
    for packed in 0_u128..16 {
        let input = matrix_from_packed::<2, 2>(packed);
        for first in operations.iter().copied() {
            for second in operations.iter().copied() {
                let program = [first, second];
                let eager =
                    trace_dual_view_program(input, &program, DualViewPolicy::EagerDual).unwrap();
                for policy in LazyViewPolicy::ALL {
                    let lazy = trace_lazy_view_program(input, &program, policy).unwrap();
                    assert_eq!(lazy.state, eager.state);
                    assert_eq!(lazy.observations, eager.observations);
                    assert_eq!(lazy.cost.validated_operations, 2);
                    assert_eq!(lazy.cache_consistency_checks, 2);
                    assert!(lazy.setup_conversion_excluded);
                    assert!(lazy.result_conversion_excluded);
                    assert!(lazy.verification_checks_excluded);
                }
            }
        }
    }
}

#[test]
fn repeated_secondary_reads_miss_fill_then_hit() {
    let input = StateMatrix::<4, 3>::new([state(1), state(2), state(4), state(7)]).unwrap();

    let plane_reads = [
        StateViewOperation::ReadPlane { dimension: 1 },
        StateViewOperation::ReadPlane { dimension: 1 },
    ];
    let trace = trace_lazy_view_program(input, &plane_reads, LazyViewPolicy::RowPrimary).unwrap();
    assert_eq!(trace.cost.cache_misses, 1);
    assert_eq!(trace.cost.cache_read_fills, 1);
    assert_eq!(trace.cost.cache_hits, 1);
    assert_eq!(trace.cost.row_reads, 4);
    assert_eq!(trace.cost.plane_word_reads, 1);
    assert_eq!(trace.cost.initial_representation_bits, 12);
    assert_eq!(trace.cost.peak_representation_bits, 16);
    assert_eq!(trace.cost.final_representation_bits, 16);

    let row_reads = [
        StateViewOperation::ReadRow { item: 2 },
        StateViewOperation::ReadRow { item: 2 },
    ];
    let trace = trace_lazy_view_program(input, &row_reads, LazyViewPolicy::PlanePrimary).unwrap();
    assert_eq!(trace.cost.cache_misses, 1);
    assert_eq!(trace.cost.cache_read_fills, 1);
    assert_eq!(trace.cost.cache_hits, 1);
    assert_eq!(trace.cost.plane_word_reads, 3);
    assert_eq!(trace.cost.row_reads, 1);
    assert_eq!(trace.cost.initial_representation_bits, 12);
    assert_eq!(trace.cost.peak_representation_bits, 15);
    assert_eq!(trace.cost.final_representation_bits, 15);
}

#[test]
fn row_primary_invalidates_only_changed_cached_planes() {
    let input = StateMatrix::<4, 3>::new([state(0), state(0), state(0), state(0)]).unwrap();
    let program = [
        StateViewOperation::ReadPlane { dimension: 0 },
        StateViewOperation::ReadPlane { dimension: 1 },
        StateViewOperation::ReplaceRow {
            item: 0,
            value: state(0b001),
        },
        StateViewOperation::ReadPlane { dimension: 1 },
        StateViewOperation::ReadPlane { dimension: 0 },
    ];
    let trace = trace_lazy_view_program(input, &program, LazyViewPolicy::RowPrimary).unwrap();
    assert_eq!(trace.cost.cache_invalidations, 1);
    assert_eq!(trace.cost.cache_misses, 3);
    assert_eq!(trace.cost.cache_hits, 1);
    assert_eq!(trace.cost.peak_representation_bits, 20);
    assert_eq!(trace.cost.final_representation_bits, 20);
}

#[test]
fn plane_primary_invalidates_only_changed_cached_rows() {
    let input = StateMatrix::<3, 3>::new([state(0), state(0), state(0)]).unwrap();
    let program = [
        StateViewOperation::ReadRow { item: 0 },
        StateViewOperation::ReadRow { item: 1 },
        StateViewOperation::ReplacePlane {
            dimension: 0,
            item_mask: 0b001,
        },
        StateViewOperation::ReadRow { item: 1 },
        StateViewOperation::ReadRow { item: 0 },
    ];
    let trace = trace_lazy_view_program(input, &program, LazyViewPolicy::PlanePrimary).unwrap();
    assert_eq!(trace.cost.cache_invalidations, 1);
    assert_eq!(trace.cost.cache_misses, 3);
    assert_eq!(trace.cost.cache_hits, 1);
    assert_eq!(trace.cost.peak_representation_bits, 15);
    assert_eq!(trace.cost.final_representation_bits, 15);
}

#[test]
fn opposite_writes_allocate_clean_cache_slices() {
    let input = StateMatrix::<4, 3>::new([state(0), state(0), state(0), state(0)]).unwrap();
    let plane_program = [
        StateViewOperation::ReplacePlane {
            dimension: 2,
            item_mask: 0b1010,
        },
        StateViewOperation::ReadPlane { dimension: 2 },
    ];
    let trace = trace_lazy_view_program(input, &plane_program, LazyViewPolicy::RowPrimary).unwrap();
    assert_eq!(trace.cost.cache_write_allocations, 1);
    assert_eq!(trace.cost.cache_read_fills, 0);
    assert_eq!(trace.cost.cache_hits, 1);
    assert_eq!(trace.cost.final_representation_bits, 16);

    let row_program = [
        StateViewOperation::ReplaceRow {
            item: 3,
            value: state(0b101),
        },
        StateViewOperation::ReadRow { item: 3 },
    ];
    let trace = trace_lazy_view_program(input, &row_program, LazyViewPolicy::PlanePrimary).unwrap();
    assert_eq!(trace.cost.cache_write_allocations, 1);
    assert_eq!(trace.cost.cache_read_fills, 0);
    assert_eq!(trace.cost.cache_hits, 1);
    assert_eq!(trace.cost.final_representation_bits, 15);
}

#[test]
fn cache_storage_grows_only_with_materialized_slices() {
    let input = StateMatrix::<4, 3>::new([state(0), state(1), state(2), state(4)]).unwrap();
    let one_plane = [StateViewOperation::ReadPlane { dimension: 0 }];
    let all_planes = [
        StateViewOperation::ReadPlane { dimension: 0 },
        StateViewOperation::ReadPlane { dimension: 1 },
        StateViewOperation::ReadPlane { dimension: 2 },
    ];
    let partial = trace_lazy_view_program(input, &one_plane, LazyViewPolicy::RowPrimary).unwrap();
    let full = trace_lazy_view_program(input, &all_planes, LazyViewPolicy::RowPrimary).unwrap();
    assert_eq!(partial.cost.final_representation_bits, 16);
    assert_eq!(full.cost.final_representation_bits, 24);

    let eager = trace_dual_view_program(input, &[], DualViewPolicy::EagerDual).unwrap();
    assert_eq!(eager.cost.stored_representation_bits, 24);
}

#[test]
fn invalid_programs_return_no_lazy_trace() {
    let input = StateMatrix::<2, 2>::new([state(1), state(2)]).unwrap();
    let invalid = [
        StateViewOperation::ReadRow { item: 0 },
        StateViewOperation::ReplacePlane {
            dimension: 1,
            item_mask: 0b100,
        },
    ];
    for policy in LazyViewPolicy::ALL {
        assert!(matches!(
            trace_lazy_view_program(input, &invalid, policy),
            Err(DualViewError::ItemMaskOutOfRange { operation: 1, .. })
        ));
    }
}

#[test]
fn observations_remain_typed_and_ordered_across_phase_changes() {
    let input = StateMatrix::<3, 2>::new([state(1), state(2), state(3)]).unwrap();
    let before = input;
    let program = [
        StateViewOperation::ReadPlane { dimension: 0 },
        StateViewOperation::ReplaceRow {
            item: 1,
            value: state(1),
        },
        StateViewOperation::ReadRow { item: 1 },
        StateViewOperation::ReadPlane { dimension: 0 },
    ];
    let eager = trace_dual_view_program(input, &program, DualViewPolicy::EagerDual).unwrap();
    for policy in LazyViewPolicy::ALL {
        let lazy = trace_lazy_view_program(input, &program, policy).unwrap();
        assert_eq!(lazy.state, eager.state);
        assert_eq!(lazy.observations, eager.observations);
        assert!(matches!(
            lazy.observations[0],
            StateViewObservation::Plane { .. }
        ));
        assert!(matches!(
            lazy.observations[1],
            StateViewObservation::Row { .. }
        ));
    }
    assert_eq!(input, before);
}
