use squarebit::{
    assess_feature_policy_switching, evaluate_feature_view_policy_holdout, generate_view_workload,
    DeploymentComparison, DimBit, FeatureDeploymentCosts, FeaturePolicyHoldout,
    FeatureSwitchingError, StateMatrix, ViewCostMetric, ViewLossTerm, ViewReplacementPolicy,
    ViewTraceCorpus, ViewTraceOrigin, ViewTraceRecord, ViewWorkloadFamily,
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

fn mixed_holdout(test_plane_first: bool) -> FeaturePolicyHoldout {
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
    let row = record("test-row", "source:test-row", ViewWorkloadFamily::RowScan);
    let plane_1 = record(
        "test-plane-1",
        "source:test-plane-1",
        ViewWorkloadFamily::PlaneScan,
    );
    let plane_2 = record(
        "test-plane-2",
        "source:test-plane-2",
        ViewWorkloadFamily::PlaneScan,
    );
    let records = if test_plane_first {
        vec![plane_1, plane_2, row]
    } else {
        vec![row, plane_1, plane_2]
    };
    evaluate_feature_view_policy_holdout(&training, &corpus("test-mixed", records), &miss_loss())
        .unwrap()
}

#[test]
fn zero_overhead_reproduces_logical_feature_loss() {
    let holdout = mixed_holdout(false);
    let result =
        assess_feature_policy_switching(&holdout, FeatureDeploymentCosts::default()).unwrap();
    assert_eq!(result.logical_feature_loss, 0);
    assert_eq!(result.feature_deployment_loss, 0);
    assert_eq!(result.static_deployment_loss, 6);
    assert_eq!(result.orientation_changes, 1);
    assert_eq!(result.replacement_changes, 0);
    assert_eq!(result.capacity_changes, 1);
    assert_eq!(
        result.comparison,
        DeploymentComparison::FeatureBetter { by: 6 }
    );
}

#[test]
fn orientation_cost_has_exact_better_tie_worse_break_even() {
    let holdout = mixed_holdout(false);
    for (cost, expected) in [
        (5, DeploymentComparison::FeatureBetter { by: 1 }),
        (6, DeploymentComparison::Tie),
        (7, DeploymentComparison::FeatureWorse { by: 1 }),
    ] {
        let result = assess_feature_policy_switching(
            &holdout,
            FeatureDeploymentCosts {
                orientation_change: cost,
                ..FeatureDeploymentCosts::default()
            },
        )
        .unwrap();
        assert_eq!(result.orientation_changes, 1);
        assert_eq!(result.feature_deployment_loss, cost);
        assert_eq!(result.comparison, expected);
    }
}

#[test]
fn classification_cost_alone_can_erase_the_gain() {
    let holdout = mixed_holdout(false);
    let result = assess_feature_policy_switching(
        &holdout,
        FeatureDeploymentCosts {
            classification_per_trace: 2,
            ..FeatureDeploymentCosts::default()
        },
    )
    .unwrap();
    assert_eq!(result.trace_count, 3);
    assert_eq!(result.classification_charge, 6);
    assert_eq!(result.feature_deployment_loss, 6);
    assert_eq!(result.comparison, DeploymentComparison::Tie);
}

#[test]
fn deployment_order_changes_switch_count_and_outcome() {
    let costs = FeatureDeploymentCosts {
        orientation_change: 4,
        ..FeatureDeploymentCosts::default()
    };
    let row_first = assess_feature_policy_switching(&mixed_holdout(false), costs).unwrap();
    let plane_first = assess_feature_policy_switching(&mixed_holdout(true), costs).unwrap();
    assert_eq!(
        row_first.logical_feature_loss,
        plane_first.logical_feature_loss
    );
    assert_eq!(
        row_first.static_deployment_loss,
        plane_first.static_deployment_loss
    );
    assert_eq!(row_first.orientation_changes, 1);
    assert_eq!(plane_first.orientation_changes, 2);
    assert_eq!(
        row_first.comparison,
        DeploymentComparison::FeatureBetter { by: 2 }
    );
    assert_eq!(
        plane_first.comparison,
        DeploymentComparison::FeatureWorse { by: 2 }
    );
}

#[test]
fn unseen_class_fallback_has_no_switch_but_positive_classifier_penalty() {
    let training = corpus(
        "train-row",
        vec![record("train", "source:train", ViewWorkloadFamily::RowScan)],
    );
    let test = corpus(
        "test-plane",
        vec![record("test", "source:test", ViewWorkloadFamily::PlaneScan)],
    );
    let holdout = evaluate_feature_view_policy_holdout(&training, &test, &miss_loss()).unwrap();
    let result = assess_feature_policy_switching(
        &holdout,
        FeatureDeploymentCosts {
            classification_per_trace: 1,
            ..FeatureDeploymentCosts::default()
        },
    )
    .unwrap();
    assert_eq!(result.orientation_changes, 0);
    assert_eq!(result.replacement_changes, 0);
    assert_eq!(result.capacity_changes, 0);
    assert_eq!(result.logical_feature_loss, 9);
    assert_eq!(result.feature_deployment_loss, 10);
    assert_eq!(result.static_deployment_loss, 9);
    assert_eq!(
        result.comparison,
        DeploymentComparison::FeatureWorse { by: 1 }
    );
}

#[test]
fn every_changed_key_component_is_charged_independently() {
    let mut holdout = mixed_holdout(false);
    let initial = holdout.static_baseline.selected_key;
    let target = holdout
        .static_baseline
        .candidates
        .iter()
        .map(|candidate| candidate.key)
        .find(|key| {
            key.orientation != initial.orientation
                && key.replacement_policy == ViewReplacementPolicy::Fifo
                && key.capacity_slices == 1
        })
        .unwrap();
    holdout.test_decisions[0].selected_key = target;
    let result = assess_feature_policy_switching(
        &holdout,
        FeatureDeploymentCosts {
            classification_per_trace: 2,
            orientation_change: 3,
            replacement_change: 5,
            capacity_change: 7,
        },
    )
    .unwrap();
    let first = &result.transitions[0];
    assert!(first.orientation_changed);
    assert!(first.replacement_changed);
    assert!(first.capacity_changed);
    assert_eq!(first.classification_charge, 2);
    assert_eq!(first.orientation_charge, 3);
    assert_eq!(first.replacement_charge, 5);
    assert_eq!(first.capacity_charge, 7);
}

#[test]
fn inconsistent_holdout_unknown_key_and_overflow_fail_closed() {
    let mut inconsistent = mixed_holdout(false);
    inconsistent.selected_test_loss = 1;
    assert_eq!(
        assess_feature_policy_switching(&inconsistent, FeatureDeploymentCosts::default()),
        Err(FeatureSwitchingError::InconsistentFeatureLoss)
    );

    let mut unknown = mixed_holdout(false);
    unknown.test_decisions[0].selected_key.capacity_slices = usize::MAX;
    assert_eq!(
        assess_feature_policy_switching(&unknown, FeatureDeploymentCosts::default()),
        Err(FeatureSwitchingError::UnknownDecisionKey)
    );

    assert_eq!(
        assess_feature_policy_switching(
            &mixed_holdout(false),
            FeatureDeploymentCosts {
                classification_per_trace: u128::MAX,
                ..FeatureDeploymentCosts::default()
            }
        ),
        Err(FeatureSwitchingError::ArithmeticOverflow)
    );
}
