use squarebit::{
    trace_bounded_view_program, trace_bounded_view_program_with_replacement,
    trace_dual_view_program, BoundedViewError, DimBit, DualViewError, DualViewPolicy,
    LazyViewPolicy, StateMatrix, StateViewOperation, ViewReplacementPolicy,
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
fn every_capacity_and_policy_matches_eager_for_all_two_operation_programs() {
    let operations = operations();
    for packed in 0_u128..16 {
        let input = matrix_from_packed::<2, 2>(packed);
        for first in operations.iter().copied() {
            for second in operations.iter().copied() {
                let program = [first, second];
                let eager =
                    trace_dual_view_program(input, &program, DualViewPolicy::EagerDual).unwrap();
                for policy in LazyViewPolicy::ALL {
                    for replacement in ViewReplacementPolicy::ALL {
                        for capacity in 0..=2 {
                            let bounded = trace_bounded_view_program_with_replacement(
                                input,
                                &program,
                                policy,
                                capacity,
                                replacement,
                            )
                            .unwrap();
                            assert_eq!(bounded.state, eager.state);
                            assert_eq!(bounded.observations, eager.observations);
                            assert_eq!(bounded.cost.cache_capacity_slices, capacity);
                            assert_eq!(bounded.cache_consistency_checks, 2);
                            assert_eq!(bounded.occupancy_checks, 2);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn zero_capacity_bypasses_without_retaining_slices() {
    let input = StateMatrix::<4, 3>::new([state(1), state(2), state(4), state(7)]).unwrap();
    let reads = [
        StateViewOperation::ReadPlane { dimension: 1 },
        StateViewOperation::ReadPlane { dimension: 1 },
    ];
    let trace = trace_bounded_view_program(input, &reads, LazyViewPolicy::RowPrimary, 0).unwrap();
    assert_eq!(trace.cost.cache_misses, 2);
    assert_eq!(trace.cost.cache_bypasses, 2);
    assert_eq!(trace.cost.cache_hits, 0);
    assert_eq!(trace.cost.cache_read_fills, 0);
    assert_eq!(trace.cost.cache_evictions, 0);
    assert_eq!(trace.cost.initial_representation_bits, 12);
    assert_eq!(trace.cost.peak_representation_bits, 12);
    assert_eq!(trace.cost.final_representation_bits, 12);

    let write = [StateViewOperation::ReplacePlane {
        dimension: 2,
        item_mask: 0b1010,
    }];
    let trace = trace_bounded_view_program(input, &write, LazyViewPolicy::RowPrimary, 0).unwrap();
    assert_eq!(trace.cost.cache_bypasses, 1);
    assert_eq!(trace.cost.cache_write_allocations, 0);
    assert_eq!(trace.cost.final_representation_bits, 12);
}

#[test]
fn lru_reuse_and_eviction_order_are_deterministic() {
    let input = StateMatrix::<4, 3>::new([state(0), state(1), state(2), state(4)]).unwrap();
    let program = [
        StateViewOperation::ReadPlane { dimension: 0 },
        StateViewOperation::ReadPlane { dimension: 1 },
        StateViewOperation::ReadPlane { dimension: 0 },
        StateViewOperation::ReadPlane { dimension: 2 },
        StateViewOperation::ReadPlane { dimension: 1 },
        StateViewOperation::ReadPlane { dimension: 2 },
        StateViewOperation::ReadPlane { dimension: 0 },
    ];
    let trace = trace_bounded_view_program(input, &program, LazyViewPolicy::RowPrimary, 2).unwrap();
    assert_eq!(trace.cost.cache_hits, 2);
    assert_eq!(trace.cost.cache_misses, 5);
    assert_eq!(trace.cost.cache_evictions, 3);
    assert_eq!(trace.cost.cache_invalidations, 0);
    assert_eq!(trace.cost.peak_representation_bits, 20);
    assert_eq!(trace.cost.final_representation_bits, 20);
}

#[test]
fn eviction_and_write_invalidation_remain_distinct() {
    let input = StateMatrix::<4, 3>::new([state(0), state(0), state(0), state(0)]).unwrap();
    let program = [
        StateViewOperation::ReadPlane { dimension: 0 },
        StateViewOperation::ReadPlane { dimension: 1 },
        StateViewOperation::ReplaceRow {
            item: 0,
            value: state(0b001),
        },
        StateViewOperation::ReadPlane { dimension: 2 },
    ];
    let trace = trace_bounded_view_program(input, &program, LazyViewPolicy::RowPrimary, 2).unwrap();
    assert_eq!(trace.cost.cache_invalidations, 1);
    assert_eq!(trace.cost.cache_evictions, 0);

    let eviction_program = [
        StateViewOperation::ReadPlane { dimension: 0 },
        StateViewOperation::ReadPlane { dimension: 1 },
        StateViewOperation::ReadPlane { dimension: 2 },
    ];
    let trace = trace_bounded_view_program(input, &eviction_program, LazyViewPolicy::RowPrimary, 2)
        .unwrap();
    assert_eq!(trace.cost.cache_invalidations, 0);
    assert_eq!(trace.cost.cache_evictions, 1);
}

#[test]
fn write_allocation_obeys_capacity_and_refreshes_cached_writes() {
    let input = StateMatrix::<4, 3>::new([state(0), state(0), state(0), state(0)]).unwrap();
    let program = [
        StateViewOperation::ReadPlane { dimension: 0 },
        StateViewOperation::ReplacePlane {
            dimension: 1,
            item_mask: 0b1010,
        },
        StateViewOperation::ReadPlane { dimension: 1 },
        StateViewOperation::ReplacePlane {
            dimension: 1,
            item_mask: 0b0101,
        },
    ];
    let trace = trace_bounded_view_program(input, &program, LazyViewPolicy::RowPrimary, 1).unwrap();
    assert_eq!(trace.cost.cache_read_fills, 1);
    assert_eq!(trace.cost.cache_write_allocations, 1);
    assert_eq!(trace.cost.cached_write_updates, 1);
    assert_eq!(trace.cost.cache_evictions, 1);
    assert_eq!(trace.cost.cache_hits, 1);
    assert_eq!(trace.cost.final_representation_bits, 16);
}

#[test]
fn working_set_within_capacity_hits_while_oversized_set_thrashes() {
    let input = StateMatrix::<4, 3>::new([state(0), state(1), state(2), state(4)]).unwrap();
    let reuse = [
        StateViewOperation::ReadPlane { dimension: 0 },
        StateViewOperation::ReadPlane { dimension: 0 },
        StateViewOperation::ReadPlane { dimension: 0 },
        StateViewOperation::ReadPlane { dimension: 0 },
    ];
    let reuse = trace_bounded_view_program(input, &reuse, LazyViewPolicy::RowPrimary, 1).unwrap();
    assert_eq!(reuse.cost.cache_misses, 1);
    assert_eq!(reuse.cost.cache_hits, 3);
    assert_eq!(reuse.cost.cache_evictions, 0);

    let thrash = [
        StateViewOperation::ReadPlane { dimension: 0 },
        StateViewOperation::ReadPlane { dimension: 1 },
        StateViewOperation::ReadPlane { dimension: 0 },
        StateViewOperation::ReadPlane { dimension: 1 },
    ];
    let thrash = trace_bounded_view_program(input, &thrash, LazyViewPolicy::RowPrimary, 1).unwrap();
    assert_eq!(thrash.cost.cache_misses, 4);
    assert_eq!(thrash.cost.cache_hits, 0);
    assert_eq!(thrash.cost.cache_evictions, 3);
}

#[test]
fn capacity_and_program_errors_prevent_a_trace() {
    let input = StateMatrix::<2, 2>::new([state(1), state(2)]).unwrap();
    assert_eq!(
        trace_bounded_view_program(input, &[], LazyViewPolicy::RowPrimary, 3),
        Err(BoundedViewError::CapacityOutOfRange {
            policy: LazyViewPolicy::RowPrimary,
            capacity: 3,
            maximum: 2
        })
    );
    let invalid = [StateViewOperation::ReadRow { item: 2 }];
    assert!(matches!(
        trace_bounded_view_program(input, &invalid, LazyViewPolicy::PlanePrimary, 1),
        Err(BoundedViewError::Program(DualViewError::ItemOutOfRange {
            operation: 0,
            ..
        }))
    ));
}

#[test]
fn plane_primary_capacity_uses_row_slice_width() {
    let input = StateMatrix::<4, 3>::new([state(0), state(1), state(2), state(4)]).unwrap();
    let reads = [
        StateViewOperation::ReadRow { item: 0 },
        StateViewOperation::ReadRow { item: 1 },
    ];
    let trace = trace_bounded_view_program(input, &reads, LazyViewPolicy::PlanePrimary, 2).unwrap();
    assert_eq!(trace.cost.initial_representation_bits, 12);
    assert_eq!(trace.cost.peak_representation_bits, 18);
    assert_eq!(trace.cost.final_representation_bits, 18);
    assert_eq!(trace.state, input);
}
