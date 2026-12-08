use squarebit::{
    evaluate_feature_view_policy_holdout, extract_view_access_features, generate_view_workload,
    DimBit, FeaturePolicyError, LazyViewPolicy, StateMatrix, StateViewOperation, StaticPolicyError,
    ViewAccessClass, ViewCostMetric, ViewLossTerm, ViewTraceCorpus, ViewTraceOrigin,
    ViewTraceRecord, ViewWorkloadFamily,
};

fn state(value: u128) -> DimBit<3> {
    DimBit::new(value).unwrap()
}

fn record(id: &str, source: &str, family: ViewWorkloadFamily) -> ViewTraceRecord<3, 3> {
    ViewTraceRecord::new(
        id,
        ViewTraceOrigin::Synthetic,
        source,
        StateMatrix::new([state(0), state(1), state(6)]).unwrap(),
        generate_view_workload::<3, 3>(family, 3).unwrap(),
    )
    .unwrap()
}

fn corpus(id: &str, records: Vec<ViewTraceRecord<3, 3>>) -> ViewTraceCorpus<3, 3> {
    ViewTraceCorpus::new(id, 1, records).unwrap()
}

fn miss_loss() -> [ViewLossTerm; 1] {
    [ViewLossTerm {
        metric: ViewCostMetric::CacheMisses,
        weight: 1,
    }]
}

#[test]
fn feature_counts_reads_and_writes_without_inspecting_values_or_addresses() {
    let first = [
        StateViewOperation::ReadRow { item: 0 },
        StateViewOperation::ReplaceRow {
            item: 1,
            value: state(7),
        },
        StateViewOperation::ReadPlane { dimension: 2 },
    ];
    let second = [
        StateViewOperation::ReadRow { item: 2 },
        StateViewOperation::ReplaceRow {
            item: 0,
            value: state(0),
        },
        StateViewOperation::ReplacePlane {
            dimension: 0,
            item_mask: 0b101,
        },
    ];
    let first = extract_view_access_features(&first);
    let second = extract_view_access_features(&second);
    assert_eq!(first, second);
    assert_eq!(first.row_operations, 2);
    assert_eq!(first.plane_operations, 1);
    assert_eq!(first.class(), ViewAccessClass::RowDominant);

    let balanced = extract_view_access_features(&[
        StateViewOperation::ReplaceRow {
            item: 0,
            value: state(1),
        },
        StateViewOperation::ReplacePlane {
            dimension: 1,
            item_mask: 0b010,
        },
    ]);
    assert_eq!(balanced.class(), ViewAccessClass::Balanced);
}

#[test]
fn observed_row_and_plane_classes_remove_static_mixture_shift_regret() {
    let training = corpus(
        "train-mixed",
        vec![
            record("train-row", "source:train-row", ViewWorkloadFamily::RowScan),
            record(
                "train-plane",
                "source:train-plane",
                ViewWorkloadFamily::PlaneScan,
            ),
        ],
    );
    let test = corpus(
        "test-plane-heavy",
        vec![
            record("test-row", "source:test-row", ViewWorkloadFamily::RowScan),
            record(
                "test-plane-1",
                "source:test-plane-1",
                ViewWorkloadFamily::PlaneScan,
            ),
            record(
                "test-plane-2",
                "source:test-plane-2",
                ViewWorkloadFamily::PlaneScan,
            ),
        ],
    );
    let result = evaluate_feature_view_policy_holdout(&training, &test, &miss_loss()).unwrap();
    assert_eq!(result.static_baseline.selected_test_loss, 6);
    assert_eq!(result.selected_test_loss, 0);
    assert_eq!(result.class_oracle_loss, 0);
    assert_eq!(result.class_oracle_regret, 0);
    assert_eq!(result.per_trace_oracle_loss, 0);
    assert_eq!(result.per_trace_oracle_regret, 0);
    assert!(result.test_decisions.iter().all(|decision| {
        !decision.used_global_static_fallback
            && match decision.class {
                ViewAccessClass::RowDominant => {
                    decision.selected_key.orientation == LazyViewPolicy::RowPrimary
                }
                ViewAccessClass::PlaneDominant => {
                    decision.selected_key.orientation == LazyViewPolicy::PlanePrimary
                }
                ViewAccessClass::Balanced => false,
            }
    }));
}

#[test]
fn unseen_plane_class_falls_back_and_reproduces_static_failure() {
    let training = corpus(
        "train-rows",
        vec![record(
            "train-row",
            "source:train-row",
            ViewWorkloadFamily::RowScan,
        )],
    );
    let test = corpus(
        "test-planes",
        vec![record(
            "test-plane",
            "source:test-plane",
            ViewWorkloadFamily::PlaneScan,
        )],
    );
    let result = evaluate_feature_view_policy_holdout(&training, &test, &miss_loss()).unwrap();
    let plane_model = result
        .class_models
        .iter()
        .find(|model| model.class == ViewAccessClass::PlaneDominant)
        .unwrap();
    assert_eq!(plane_model.training_trace_count, 0);
    assert!(plane_model.global_static_fallback);
    assert_eq!(plane_model.minimum_training_loss, None);
    assert_eq!(
        plane_model.selected_key,
        result.static_baseline.selected_key
    );
    assert!(result.test_decisions[0].used_global_static_fallback);
    assert_eq!(result.selected_test_loss, 9);
    assert_eq!(result.static_baseline.selected_test_loss, 9);
    assert_eq!(result.class_oracle_loss, 0);
    assert_eq!(result.class_oracle_regret, 9);
    assert_eq!(result.per_trace_oracle_regret, 9);
}

#[test]
fn selected_loss_respects_class_and_per_trace_oracle_bounds() {
    let training = corpus(
        "train",
        vec![
            record("row", "source:row", ViewWorkloadFamily::RowScan),
            record("plane", "source:plane", ViewWorkloadFamily::PlaneScan),
            record("phase", "source:phase", ViewWorkloadFamily::PhaseShift),
        ],
    );
    let test = corpus(
        "test",
        vec![
            record("test-row", "source:test-row", ViewWorkloadFamily::RowScan),
            record(
                "test-plane",
                "source:test-plane",
                ViewWorkloadFamily::PlaneScan,
            ),
            record(
                "test-phase",
                "source:test-phase",
                ViewWorkloadFamily::PhaseShift,
            ),
        ],
    );
    let result = evaluate_feature_view_policy_holdout(&training, &test, &miss_loss()).unwrap();
    assert!(result.selected_test_loss >= result.class_oracle_loss);
    assert!(result.class_oracle_loss >= result.per_trace_oracle_loss);
    for decision in result.test_decisions {
        assert!(decision.selected_loss >= decision.per_trace_oracle_loss);
    }
}

#[test]
fn record_order_does_not_change_models_or_aggregate_regret() {
    let train_row = record("train-row", "source:train-row", ViewWorkloadFamily::RowScan);
    let train_plane = record(
        "train-plane",
        "source:train-plane",
        ViewWorkloadFamily::PlaneScan,
    );
    let test_row = record("test-row", "source:test-row", ViewWorkloadFamily::RowScan);
    let test_plane = record(
        "test-plane",
        "source:test-plane",
        ViewWorkloadFamily::PlaneScan,
    );
    let forward = evaluate_feature_view_policy_holdout(
        &corpus("train", vec![train_row.clone(), train_plane.clone()]),
        &corpus("test", vec![test_row.clone(), test_plane.clone()]),
        &miss_loss(),
    )
    .unwrap();
    let reverse = evaluate_feature_view_policy_holdout(
        &corpus("train", vec![train_plane, train_row]),
        &corpus("test", vec![test_plane, test_row]),
        &miss_loss(),
    )
    .unwrap();
    assert_eq!(forward.class_models, reverse.class_models);
    assert_eq!(
        forward.static_baseline.candidates,
        reverse.static_baseline.candidates
    );
    assert_eq!(forward.selected_test_loss, reverse.selected_test_loss);
    assert_eq!(forward.class_oracles, reverse.class_oracles);
    assert_eq!(forward.class_oracle_regret, reverse.class_oracle_regret);
    assert_eq!(
        forward.per_trace_oracle_regret,
        reverse.per_trace_oracle_regret
    );
}

#[test]
fn static_loss_and_split_failures_are_preserved() {
    let training = corpus(
        "same",
        vec![record("train", "source:train", ViewWorkloadFamily::RowScan)],
    );
    let test = corpus(
        "same",
        vec![record("test", "source:test", ViewWorkloadFamily::RowScan)],
    );
    assert!(matches!(
        evaluate_feature_view_policy_holdout(&training, &test, &miss_loss()),
        Err(FeaturePolicyError::Static(
            StaticPolicyError::SameCorpusId { .. }
        ))
    ));
    assert!(matches!(
        evaluate_feature_view_policy_holdout(&training, &test, &[]),
        Err(FeaturePolicyError::Static(StaticPolicyError::EmptyLoss))
    ));
}
