use squarebit::{
    generate_view_workload, trace_bounded_view_program,
    trace_bounded_view_program_with_replacement, trace_dual_view_program,
    trace_view_workload_bakeoff, DimBit, DualViewPolicy, LazyViewPolicy, StateMatrix,
    StateViewOperation, ViewReplacementPolicy, ViewWorkloadError, ViewWorkloadFamily,
};

fn state<const DIMENSIONS: usize>(value: u128) -> DimBit<DIMENSIONS> {
    DimBit::new(value).expect("test state fits")
}

fn input() -> StateMatrix<3, 3> {
    StateMatrix::new([state(0), state(1), state(6)]).unwrap()
}

#[test]
fn legacy_bounded_api_is_exactly_explicit_lru() {
    let operations = generate_view_workload::<3, 3>(ViewWorkloadFamily::PhaseShift, 2).unwrap();
    for orientation in LazyViewPolicy::ALL {
        for capacity in 0..=3 {
            let legacy = trace_bounded_view_program(input(), &operations, orientation, capacity);
            let explicit = trace_bounded_view_program_with_replacement(
                input(),
                &operations,
                orientation,
                capacity,
                ViewReplacementPolicy::Lru,
            );
            assert_eq!(legacy, explicit);
        }
    }
}

#[test]
fn lru_hit_refresh_distinguishes_it_from_fifo() {
    let operations = [
        StateViewOperation::ReadPlane { dimension: 0 },
        StateViewOperation::ReadPlane { dimension: 1 },
        StateViewOperation::ReadPlane { dimension: 0 },
        StateViewOperation::ReadPlane { dimension: 2 },
        StateViewOperation::ReadPlane { dimension: 0 },
    ];
    let lru = trace_bounded_view_program_with_replacement(
        input(),
        &operations,
        LazyViewPolicy::RowPrimary,
        2,
        ViewReplacementPolicy::Lru,
    )
    .unwrap();
    let fifo = trace_bounded_view_program_with_replacement(
        input(),
        &operations,
        LazyViewPolicy::RowPrimary,
        2,
        ViewReplacementPolicy::Fifo,
    )
    .unwrap();
    assert_eq!((lru.cost.cache_hits, lru.cost.cache_misses), (2, 3));
    assert_eq!((fifo.cost.cache_hits, fifo.cost.cache_misses), (1, 4));
    assert_eq!(lru.cost.cache_evictions, 1);
    assert_eq!(fifo.cost.cache_evictions, 2);
    assert_eq!(lru.state, fifo.state);
    assert_eq!(lru.observations, fifo.observations);
}

#[test]
fn fifo_cached_write_does_not_refresh_insertion_order() {
    let operations = [
        StateViewOperation::ReadPlane { dimension: 0 },
        StateViewOperation::ReadPlane { dimension: 1 },
        StateViewOperation::ReplacePlane {
            dimension: 0,
            item_mask: 0b101,
        },
        StateViewOperation::ReadPlane { dimension: 2 },
        StateViewOperation::ReadPlane { dimension: 0 },
    ];
    let lru = trace_bounded_view_program_with_replacement(
        input(),
        &operations,
        LazyViewPolicy::RowPrimary,
        2,
        ViewReplacementPolicy::Lru,
    )
    .unwrap();
    let fifo = trace_bounded_view_program_with_replacement(
        input(),
        &operations,
        LazyViewPolicy::RowPrimary,
        2,
        ViewReplacementPolicy::Fifo,
    )
    .unwrap();
    assert_eq!(lru.cost.cached_write_updates, 1);
    assert_eq!(fifo.cost.cached_write_updates, 1);
    assert_eq!((lru.cost.cache_hits, lru.cost.cache_misses), (1, 3));
    assert_eq!((fifo.cost.cache_hits, fifo.cost.cache_misses), (0, 4));
}

#[test]
fn capacity_zero_is_a_replacement_policy_tie() {
    let operations = generate_view_workload::<3, 3>(ViewWorkloadFamily::PlaneScan, 3).unwrap();
    let lru = trace_bounded_view_program_with_replacement(
        input(),
        &operations,
        LazyViewPolicy::RowPrimary,
        0,
        ViewReplacementPolicy::Lru,
    )
    .unwrap();
    let fifo = trace_bounded_view_program_with_replacement(
        input(),
        &operations,
        LazyViewPolicy::RowPrimary,
        0,
        ViewReplacementPolicy::Fifo,
    )
    .unwrap();
    assert_eq!(lru.cost, fifo.cost);
    assert_eq!(lru.observations, fifo.observations);
    assert_eq!(lru.state, fifo.state);
}

#[test]
fn workload_programs_are_exact_and_deterministic() {
    let row_scan = generate_view_workload::<3, 2>(ViewWorkloadFamily::RowScan, 2).unwrap();
    assert_eq!(row_scan.len(), 6);
    assert_eq!(row_scan[0], StateViewOperation::ReadRow { item: 0 });
    assert_eq!(row_scan[2], StateViewOperation::ReadRow { item: 2 });
    assert_eq!(row_scan[3], StateViewOperation::ReadRow { item: 0 });

    let phase = generate_view_workload::<3, 2>(ViewWorkloadFamily::PhaseShift, 1).unwrap();
    assert_eq!(phase.len(), 5);
    assert_eq!(phase[3], StateViewOperation::ReadPlane { dimension: 0 });
    assert_eq!(phase[4], StateViewOperation::ReadPlane { dimension: 1 });
    assert_eq!(
        phase,
        generate_view_workload::<3, 2>(ViewWorkloadFamily::PhaseShift, 1).unwrap()
    );
}

#[test]
fn invalid_workload_parameters_return_no_program() {
    assert_eq!(
        generate_view_workload::<3, 2>(ViewWorkloadFamily::RowScan, 0),
        Err(ViewWorkloadError::ZeroCycles)
    );
    assert!(matches!(
        generate_view_workload::<3, 2>(ViewWorkloadFamily::RowHotSet { size: 4 }, 1),
        Err(ViewWorkloadError::HotSetOutOfRange { maximum: 3, .. })
    ));
    assert!(matches!(
        generate_view_workload::<3, 2>(ViewWorkloadFamily::PlaneHotSet { size: 0 }, 1),
        Err(ViewWorkloadError::HotSetOutOfRange { maximum: 2, .. })
    ));
    assert_eq!(
        generate_view_workload::<0, 2>(ViewWorkloadFamily::RowScan, 1),
        Err(ViewWorkloadError::EmptyItems)
    );
    assert_eq!(
        generate_view_workload::<2, 0>(ViewWorkloadFamily::PlaneScan, 1),
        Err(ViewWorkloadError::EmptyDimensions)
    );
}

#[test]
fn complete_bakeoff_matrix_matches_eager_semantics() {
    let families = [
        ViewWorkloadFamily::RowScan,
        ViewWorkloadFamily::PlaneScan,
        ViewWorkloadFamily::RowHotSet { size: 2 },
        ViewWorkloadFamily::PlaneHotSet { size: 2 },
        ViewWorkloadFamily::AlternatingViews,
        ViewWorkloadFamily::WriteInvalidation,
        ViewWorkloadFamily::PhaseShift,
    ];
    let rectangular = StateMatrix::<3, 2>::new([state(0), state(1), state(3)]).unwrap();
    for family in families {
        let bakeoff = trace_view_workload_bakeoff(rectangular, family, 4).unwrap();
        assert_eq!(bakeoff.candidates.len(), 14);
        let eager =
            trace_dual_view_program(rectangular, &bakeoff.operations, DualViewPolicy::EagerDual)
                .unwrap();
        for candidate in &bakeoff.candidates {
            assert_eq!(candidate.trace.state, eager.state);
            assert_eq!(candidate.trace.observations, eager.observations);
            assert_eq!(
                candidate.trace.replacement_policy,
                candidate.replacement_policy
            );
            assert_eq!(candidate.trace.policy, candidate.orientation);
            assert_eq!(
                candidate.trace.cost.cache_capacity_slices,
                candidate.capacity_slices
            );
        }
    }
}

#[test]
fn scans_expose_primary_orientation_affinity() {
    let rows = trace_view_workload_bakeoff(input(), ViewWorkloadFamily::RowScan, 2).unwrap();
    let direct_rows = rows
        .candidates
        .iter()
        .find(|candidate| {
            candidate.orientation == LazyViewPolicy::RowPrimary
                && candidate.replacement_policy == ViewReplacementPolicy::Lru
                && candidate.capacity_slices == 0
        })
        .unwrap();
    assert_eq!(direct_rows.trace.cost.row_reads, 6);
    assert_eq!(direct_rows.trace.cost.cache_misses, 0);

    let planes = trace_view_workload_bakeoff(input(), ViewWorkloadFamily::PlaneScan, 2).unwrap();
    let direct_planes = planes
        .candidates
        .iter()
        .find(|candidate| {
            candidate.orientation == LazyViewPolicy::PlanePrimary
                && candidate.replacement_policy == ViewReplacementPolicy::Fifo
                && candidate.capacity_slices == 0
        })
        .unwrap();
    assert_eq!(direct_planes.trace.cost.plane_word_reads, 6);
    assert_eq!(direct_planes.trace.cost.cache_misses, 0);
}

#[test]
fn write_workload_counts_invalidation_separately_from_eviction() {
    let operations =
        generate_view_workload::<3, 3>(ViewWorkloadFamily::WriteInvalidation, 1).unwrap();
    for replacement in ViewReplacementPolicy::ALL {
        let trace = trace_bounded_view_program_with_replacement(
            StateMatrix::new([state(0), state(0), state(0)]).unwrap(),
            &operations,
            LazyViewPolicy::RowPrimary,
            1,
            replacement,
        )
        .unwrap();
        assert_eq!(trace.cost.cache_invalidations, 1);
        assert_eq!(trace.cost.cache_evictions, 0);
        assert_eq!(trace.cost.cache_misses, 2);
    }
}
