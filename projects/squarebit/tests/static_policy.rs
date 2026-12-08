use squarebit::{
    evaluate_static_view_policy_holdout, generate_view_workload, DimBit, LazyViewPolicy,
    StateMatrix, StaticPolicyError, ViewCostMetric, ViewLossTerm, ViewReplacementPolicy,
    ViewTraceCorpus, ViewTraceOrigin, ViewTraceRecord, ViewWorkloadFamily,
};

fn state(value: u128) -> DimBit<3> {
    DimBit::new(value).unwrap()
}

fn record(
    id: &str,
    source: &str,
    family: ViewWorkloadFamily,
    cycles: usize,
) -> ViewTraceRecord<3, 3> {
    ViewTraceRecord::new(
        id,
        ViewTraceOrigin::Synthetic,
        source,
        StateMatrix::new([state(0), state(1), state(6)]).unwrap(),
        generate_view_workload::<3, 3>(family, cycles).unwrap(),
    )
    .unwrap()
}

fn corpus(
    id: &str,
    trace_id: &str,
    source: &str,
    family: ViewWorkloadFamily,
) -> ViewTraceCorpus<3, 3> {
    ViewTraceCorpus::new(id, 1, vec![record(trace_id, source, family, 3)]).unwrap()
}

fn miss_loss() -> [ViewLossTerm; 1] {
    [ViewLossTerm {
        metric: ViewCostMetric::CacheMisses,
        weight: 1,
    }]
}

#[test]
fn matched_plane_distribution_has_zero_static_holdout_regret() {
    let training = corpus(
        "train-planes",
        "train-plane-trace",
        "generator:planes:seed-1",
        ViewWorkloadFamily::PlaneScan,
    );
    let test = corpus(
        "test-planes",
        "test-plane-trace",
        "generator:planes:seed-2",
        ViewWorkloadFamily::PlaneScan,
    );
    let result = evaluate_static_view_policy_holdout(&training, &test, &miss_loss()).unwrap();
    assert_eq!(result.training_trace_count, 1);
    assert_eq!(result.test_trace_count, 1);
    assert_eq!(result.training_operations, 9);
    assert_eq!(result.test_operations, 9);
    assert_eq!(result.candidates.len(), 16);
    assert_eq!(result.training_minimizers.len(), 8);
    assert_eq!(result.test_minimizers.len(), 8);
    assert_eq!(
        result.selected_key.orientation,
        LazyViewPolicy::PlanePrimary
    );
    assert_eq!(
        result.selected_key.replacement_policy,
        ViewReplacementPolicy::Lru
    );
    assert_eq!(result.selected_key.capacity_slices, 0);
    assert_eq!(result.selected_training_loss, 0);
    assert_eq!(result.selected_test_loss, 0);
    assert_eq!(result.minimum_test_loss, 0);
    assert_eq!(result.test_regret, 0);
}

#[test]
fn plane_to_row_distribution_shift_is_a_positive_regret_negative_result() {
    let training = corpus(
        "train-planes",
        "train-plane-trace",
        "generator:planes:seed-1",
        ViewWorkloadFamily::PlaneScan,
    );
    let test = corpus(
        "test-rows",
        "test-row-trace",
        "generator:rows:seed-2",
        ViewWorkloadFamily::RowScan,
    );
    let result = evaluate_static_view_policy_holdout(&training, &test, &miss_loss()).unwrap();
    assert_eq!(
        result.selected_key.orientation,
        LazyViewPolicy::PlanePrimary
    );
    assert_eq!(result.selected_test_loss, 9);
    assert_eq!(result.minimum_test_loss, 0);
    assert_eq!(result.test_regret, 9);
    assert!(result
        .test_minimizers
        .iter()
        .all(|key| key.orientation == LazyViewPolicy::RowPrimary));
}

#[test]
fn swapping_shift_direction_changes_the_selected_orientation() {
    let training = corpus(
        "train-rows",
        "train-row-trace",
        "generator:rows:seed-1",
        ViewWorkloadFamily::RowScan,
    );
    let test = corpus(
        "test-planes",
        "test-plane-trace",
        "generator:planes:seed-2",
        ViewWorkloadFamily::PlaneScan,
    );
    let result = evaluate_static_view_policy_holdout(&training, &test, &miss_loss()).unwrap();
    assert_eq!(result.selected_key.orientation, LazyViewPolicy::RowPrimary);
    assert_eq!(result.selected_test_loss, 9);
    assert_eq!(result.minimum_test_loss, 0);
    assert_eq!(result.test_regret, 9);
}

#[test]
fn invalid_loss_terms_fail_before_selection() {
    let training = corpus(
        "train",
        "train-trace",
        "source:train",
        ViewWorkloadFamily::RowScan,
    );
    let test = corpus(
        "test",
        "test-trace",
        "source:test",
        ViewWorkloadFamily::RowScan,
    );
    assert_eq!(
        evaluate_static_view_policy_holdout(&training, &test, &[]),
        Err(StaticPolicyError::EmptyLoss)
    );
    assert_eq!(
        evaluate_static_view_policy_holdout(
            &training,
            &test,
            &[ViewLossTerm {
                metric: ViewCostMetric::CacheMisses,
                weight: 0
            }]
        ),
        Err(StaticPolicyError::ZeroWeight {
            metric: ViewCostMetric::CacheMisses
        })
    );
    assert_eq!(
        evaluate_static_view_policy_holdout(
            &training,
            &test,
            &[
                ViewLossTerm {
                    metric: ViewCostMetric::CacheMisses,
                    weight: 1
                },
                ViewLossTerm {
                    metric: ViewCostMetric::CacheMisses,
                    weight: 2
                }
            ]
        ),
        Err(StaticPolicyError::DuplicateMetric {
            metric: ViewCostMetric::CacheMisses
        })
    );
    assert_eq!(
        evaluate_static_view_policy_holdout(
            &training,
            &test,
            &[ViewLossTerm {
                metric: ViewCostMetric::CacheHits,
                weight: 1
            }]
        ),
        Err(StaticPolicyError::RewardMetricRequiresTransform {
            metric: ViewCostMetric::CacheHits
        })
    );
}

#[test]
fn direct_corpus_trace_and_source_overlap_are_rejected() {
    let training = corpus(
        "same",
        "train-trace",
        "source:train",
        ViewWorkloadFamily::RowScan,
    );
    let same_corpus = corpus(
        "same",
        "test-trace",
        "source:test",
        ViewWorkloadFamily::RowScan,
    );
    assert!(matches!(
        evaluate_static_view_policy_holdout(&training, &same_corpus, &miss_loss()),
        Err(StaticPolicyError::SameCorpusId { .. })
    ));

    let same_trace = corpus(
        "test",
        "train-trace",
        "source:test",
        ViewWorkloadFamily::RowScan,
    );
    assert!(matches!(
        evaluate_static_view_policy_holdout(&training, &same_trace, &miss_loss()),
        Err(StaticPolicyError::TraceIdOverlap { .. })
    ));

    let same_source = corpus(
        "test",
        "test-trace",
        "source:train",
        ViewWorkloadFamily::RowScan,
    );
    assert!(matches!(
        evaluate_static_view_policy_holdout(&training, &same_source, &miss_loss()),
        Err(StaticPolicyError::SourceLocatorOverlap { .. })
    ));
}

#[test]
fn loss_term_order_preserves_candidate_losses_and_selection() {
    let training = corpus(
        "train",
        "train-trace",
        "source:train",
        ViewWorkloadFamily::PhaseShift,
    );
    let test = corpus(
        "test",
        "test-trace",
        "source:test",
        ViewWorkloadFamily::PhaseShift,
    );
    let first = [
        ViewLossTerm {
            metric: ViewCostMetric::CacheMisses,
            weight: 3,
        },
        ViewLossTerm {
            metric: ViewCostMetric::PeakRepresentationBits,
            weight: 1,
        },
    ];
    let second = [first[1], first[0]];
    let first = evaluate_static_view_policy_holdout(&training, &test, &first).unwrap();
    let second = evaluate_static_view_policy_holdout(&training, &test, &second).unwrap();
    assert_eq!(first.candidates, second.candidates);
    assert_eq!(first.training_minimizers, second.training_minimizers);
    assert_eq!(first.selected_key, second.selected_key);
    assert_eq!(first.test_minimizers, second.test_minimizers);
    assert_eq!(first.test_regret, second.test_regret);
}

#[test]
fn weighted_loss_overflow_fails_the_complete_evaluation() {
    let training = corpus(
        "train",
        "train-trace",
        "source:train",
        ViewWorkloadFamily::PlaneScan,
    );
    let test = corpus(
        "test",
        "test-trace",
        "source:test",
        ViewWorkloadFamily::RowScan,
    );
    assert_eq!(
        evaluate_static_view_policy_holdout(
            &training,
            &test,
            &[ViewLossTerm {
                metric: ViewCostMetric::CacheMisses,
                weight: u128::MAX
            }]
        ),
        Err(StaticPolicyError::LossOverflow {
            metric: ViewCostMetric::CacheMisses
        })
    );
}
