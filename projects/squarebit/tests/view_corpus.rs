use squarebit::{
    analyze_view_trace_corpus, generate_view_workload, trace_view_program_bakeoff,
    trace_view_workload_bakeoff, DimBit, DualViewError, LazyViewPolicy, OptimizationDirection,
    StateMatrix, StateViewOperation, ViewCorpusError, ViewCostMetric, ViewObjective,
    ViewReplacementPolicy, ViewTraceCorpus, ViewTraceOrigin, ViewTraceRecord, ViewWorkloadFamily,
    VIEW_TRACE_CORPUS_SCHEMA_VERSION,
};

fn state(value: u128) -> DimBit<3> {
    DimBit::new(value).unwrap()
}

fn input() -> StateMatrix<3, 3> {
    StateMatrix::new([state(0), state(1), state(6)]).unwrap()
}

fn record(id: &str, family: ViewWorkloadFamily, cycles: usize) -> ViewTraceRecord<3, 3> {
    ViewTraceRecord::new(
        id,
        ViewTraceOrigin::Synthetic,
        format!("generator:{family:?}:{cycles}"),
        input(),
        generate_view_workload::<3, 3>(family, cycles).unwrap(),
    )
    .unwrap()
}

fn corpus(records: Vec<ViewTraceRecord<3, 3>>) -> ViewTraceCorpus<3, 3> {
    ViewTraceCorpus::new("control-corpus", VIEW_TRACE_CORPUS_SCHEMA_VERSION, records).unwrap()
}

#[test]
fn trace_metadata_is_typed_and_retained() {
    let record = ViewTraceRecord::new(
        "captured-1",
        ViewTraceOrigin::Captured,
        "capture://system/run/1",
        input(),
        vec![StateViewOperation::ReadRow { item: 0 }],
    )
    .unwrap();
    assert_eq!(record.trace_id(), "captured-1");
    assert_eq!(record.origin(), ViewTraceOrigin::Captured);
    assert_eq!(record.source_locator(), "capture://system/run/1");
    assert_eq!(record.input(), input());
    assert_eq!(record.operations().len(), 1);

    let corpus = corpus(vec![record]);
    assert_eq!(corpus.corpus_id(), "control-corpus");
    assert_eq!(corpus.schema_version(), 1);
    assert_eq!(corpus.records().len(), 1);
}

#[test]
fn invalid_record_and_corpus_metadata_fail_closed() {
    assert_eq!(
        ViewTraceRecord::new(
            " ",
            ViewTraceOrigin::Synthetic,
            "generator:x",
            input(),
            vec![StateViewOperation::ReadRow { item: 0 }]
        ),
        Err(ViewCorpusError::EmptyTraceId)
    );
    assert_eq!(
        ViewTraceRecord::new(
            "x",
            ViewTraceOrigin::Transcribed,
            "",
            input(),
            vec![StateViewOperation::ReadRow { item: 0 }]
        ),
        Err(ViewCorpusError::EmptySourceLocator)
    );
    assert_eq!(
        ViewTraceRecord::new(
            "x",
            ViewTraceOrigin::Synthetic,
            "generator:x",
            input(),
            vec![]
        ),
        Err(ViewCorpusError::EmptyProgram)
    );
    assert!(matches!(
        ViewTraceRecord::new(
            "x",
            ViewTraceOrigin::Captured,
            "capture:x",
            input(),
            vec![StateViewOperation::ReadRow { item: 3 }]
        ),
        Err(ViewCorpusError::Program(DualViewError::ItemOutOfRange {
            operation: 0,
            ..
        }))
    ));

    let first = record("same", ViewWorkloadFamily::RowScan, 1);
    assert!(matches!(
        ViewTraceCorpus::new("x", 1, vec![first.clone(), first]),
        Err(ViewCorpusError::DuplicateTraceId { .. })
    ));
    assert_eq!(
        ViewTraceCorpus::<3, 3>::new("x", 2, vec![]),
        Err(ViewCorpusError::UnsupportedSchema {
            received: 2,
            supported: 1
        })
    );
    assert_eq!(
        ViewTraceCorpus::<3, 3>::new("x", 1, vec![]),
        Err(ViewCorpusError::EmptyCorpus)
    );
}

#[test]
fn arbitrary_program_bakeoff_is_the_workload_wrapper() {
    let family = ViewWorkloadFamily::PhaseShift;
    let workload = trace_view_workload_bakeoff(input(), family, 3).unwrap();
    let arbitrary = trace_view_program_bakeoff(input(), &workload.operations).unwrap();
    assert_eq!(arbitrary, workload.candidates);
}

#[test]
fn objectives_must_be_nonempty_unique_and_ordered() {
    let corpus = corpus(vec![record("scan", ViewWorkloadFamily::PlaneScan, 2)]);
    assert_eq!(
        analyze_view_trace_corpus(&corpus, &[]),
        Err(ViewCorpusError::EmptyObjectives)
    );
    let duplicate = [
        ViewObjective {
            metric: ViewCostMetric::CacheMisses,
            direction: OptimizationDirection::Minimize,
        },
        ViewObjective {
            metric: ViewCostMetric::CacheMisses,
            direction: OptimizationDirection::Maximize,
        },
    ];
    assert_eq!(
        analyze_view_trace_corpus(&corpus, &duplicate),
        Err(ViewCorpusError::DuplicateObjective {
            metric: ViewCostMetric::CacheMisses
        })
    );

    let objectives = [
        ViewObjective {
            metric: ViewCostMetric::CacheHits,
            direction: OptimizationDirection::Maximize,
        },
        ViewObjective {
            metric: ViewCostMetric::PeakRepresentationBits,
            direction: OptimizationDirection::Minimize,
        },
    ];
    let analysis = analyze_view_trace_corpus(&corpus, &objectives).unwrap();
    assert_eq!(analysis.objectives, objectives);
}

#[test]
fn minimize_and_maximize_directions_reverse_the_conditional_frontier() {
    let corpus = corpus(vec![record("planes", ViewWorkloadFamily::PlaneScan, 3)]);
    let minimize = [ViewObjective {
        metric: ViewCostMetric::CacheMisses,
        direction: OptimizationDirection::Minimize,
    }];
    let minimize = analyze_view_trace_corpus(&corpus, &minimize).unwrap();
    assert_eq!(minimize.frontier.len(), 8);
    assert!(minimize
        .frontier
        .iter()
        .all(|key| key.orientation == LazyViewPolicy::PlanePrimary));

    let maximize = [ViewObjective {
        metric: ViewCostMetric::CacheMisses,
        direction: OptimizationDirection::Maximize,
    }];
    let maximize = analyze_view_trace_corpus(&corpus, &maximize).unwrap();
    assert!(maximize
        .frontier
        .iter()
        .all(|key| key.orientation == LazyViewPolicy::RowPrimary));
    assert!(maximize.frontier.iter().any(|key| {
        key.replacement_policy == ViewReplacementPolicy::Lru && key.capacity_slices == 0
    }));
    assert!(maximize.frontier.iter().any(|key| {
        key.replacement_policy == ViewReplacementPolicy::Fifo && key.capacity_slices == 0
    }));
}

#[test]
fn aggregation_counts_every_trace_and_operation_exactly_once() {
    let objectives = [ViewObjective {
        metric: ViewCostMetric::RowReads,
        direction: OptimizationDirection::Minimize,
    }];
    let one = corpus(vec![record("one", ViewWorkloadFamily::PlaneScan, 2)]);
    let two = corpus(vec![
        record("one", ViewWorkloadFamily::PlaneScan, 2),
        record("two", ViewWorkloadFamily::PlaneScan, 2),
    ]);
    let one = analyze_view_trace_corpus(&one, &objectives).unwrap();
    let two = analyze_view_trace_corpus(&two, &objectives).unwrap();
    assert_eq!(one.trace_count, 1);
    assert_eq!(two.trace_count, 2);
    assert_eq!(one.total_operations, 6);
    assert_eq!(two.total_operations, 12);
    for (single, doubled) in one.candidates.iter().zip(&two.candidates) {
        assert_eq!(single.key, doubled.key);
        assert_eq!(doubled.totals[0], single.totals[0] * 2);
    }
}

#[test]
fn record_order_does_not_change_totals_or_frontier() {
    let objectives = [
        ViewObjective {
            metric: ViewCostMetric::CacheMisses,
            direction: OptimizationDirection::Minimize,
        },
        ViewObjective {
            metric: ViewCostMetric::PeakRepresentationBits,
            direction: OptimizationDirection::Minimize,
        },
    ];
    let forward = corpus(vec![
        record("rows", ViewWorkloadFamily::RowScan, 3),
        record("planes", ViewWorkloadFamily::PlaneScan, 3),
    ]);
    let reverse = corpus(vec![
        record("planes", ViewWorkloadFamily::PlaneScan, 3),
        record("rows", ViewWorkloadFamily::RowScan, 3),
    ]);
    let forward = analyze_view_trace_corpus(&forward, &objectives).unwrap();
    let reverse = analyze_view_trace_corpus(&reverse, &objectives).unwrap();
    assert_eq!(forward.candidates, reverse.candidates);
    assert_eq!(forward.frontier, reverse.frontier);
}

#[test]
fn pressure_trace_retains_tradeoff_instead_of_selecting_a_winner() {
    let pressure = ViewTraceRecord::new(
        "pressure",
        ViewTraceOrigin::Synthetic,
        "fixture:A-B-A-C-A",
        input(),
        vec![
            StateViewOperation::ReadPlane { dimension: 0 },
            StateViewOperation::ReadPlane { dimension: 1 },
            StateViewOperation::ReadPlane { dimension: 0 },
            StateViewOperation::ReadPlane { dimension: 2 },
            StateViewOperation::ReadPlane { dimension: 0 },
        ],
    )
    .unwrap();
    let objectives = [
        ViewObjective {
            metric: ViewCostMetric::CacheHits,
            direction: OptimizationDirection::Maximize,
        },
        ViewObjective {
            metric: ViewCostMetric::PeakRepresentationBits,
            direction: OptimizationDirection::Minimize,
        },
    ];
    let analysis = analyze_view_trace_corpus(&corpus(vec![pressure]), &objectives).unwrap();
    assert!(analysis.frontier.len() > 1);
    assert!(analysis.frontier.iter().any(|key| {
        key.orientation == LazyViewPolicy::RowPrimary
            && key.replacement_policy == ViewReplacementPolicy::Lru
            && key.capacity_slices == 2
    }));
    assert!(analysis.frontier.iter().any(|key| {
        key.orientation == LazyViewPolicy::PlanePrimary && key.capacity_slices == 0
    }));
}
