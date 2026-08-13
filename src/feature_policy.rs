//! Pre-outcome operation-mix view-policy selection and holdout evaluation.

use crate::static_policy::{validate_loss, validate_split, weighted_loss};
use crate::{
    analyze_view_trace_corpus, evaluate_static_view_policy_holdout, OptimizationDirection,
    StateViewOperation, StaticPolicyError, StaticPolicyHoldout, ViewCorpusError, ViewLossTerm,
    ViewObjective, ViewPolicyKey, ViewTraceCorpus, ViewTraceRecord,
};
use std::array;
use std::error::Error;
use std::fmt;

/// Counts known before replay for one complete operation program.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ViewAccessFeatures {
    pub row_operations: u128,
    pub plane_operations: u128,
}

/// Predeclared categorical access-orientation feature.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ViewAccessClass {
    RowDominant,
    Balanced,
    PlaneDominant,
}

impl ViewAccessClass {
    pub const ALL: [Self; 3] = [Self::RowDominant, Self::Balanced, Self::PlaneDominant];

    const fn index(self) -> usize {
        match self {
            Self::RowDominant => 0,
            Self::Balanced => 1,
            Self::PlaneDominant => 2,
        }
    }
}

impl ViewAccessFeatures {
    #[must_use]
    pub const fn class(self) -> ViewAccessClass {
        if self.row_operations > self.plane_operations {
            ViewAccessClass::RowDominant
        } else if self.row_operations < self.plane_operations {
            ViewAccessClass::PlaneDominant
        } else {
            ViewAccessClass::Balanced
        }
    }
}

/// One trained class model or explicit global-static fallback.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeatureClassModel {
    pub class: ViewAccessClass,
    pub training_trace_count: usize,
    pub minimizers: Vec<ViewPolicyKey>,
    pub selected_key: ViewPolicyKey,
    pub minimum_training_loss: Option<u128>,
    pub global_static_fallback: bool,
}

/// Evaluation-only best fixed key(s) for one nonempty test class.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeatureClassOracle {
    pub class: ViewAccessClass,
    pub test_trace_count: usize,
    pub minimizers: Vec<ViewPolicyKey>,
    pub minimum_test_loss: u128,
}

/// Deployed feature decision and evaluation-only per-trace oracle.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeatureTraceDecision {
    pub trace_id: String,
    pub features: ViewAccessFeatures,
    pub class: ViewAccessClass,
    pub selected_key: ViewPolicyKey,
    pub used_global_static_fallback: bool,
    pub selected_loss: u128,
    pub per_trace_oracle_loss: u128,
}

/// Complete feature-conditioned holdout comparison.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeaturePolicyHoldout {
    pub static_baseline: StaticPolicyHoldout,
    pub class_models: Vec<FeatureClassModel>,
    pub test_decisions: Vec<FeatureTraceDecision>,
    pub class_oracles: Vec<FeatureClassOracle>,
    pub selected_test_loss: u128,
    pub class_oracle_loss: u128,
    pub class_oracle_regret: u128,
    pub per_trace_oracle_loss: u128,
    pub per_trace_oracle_regret: u128,
}

/// Static validation, corpus analysis, alignment, or checked arithmetic failure.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FeaturePolicyError {
    Static(StaticPolicyError),
    Corpus(ViewCorpusError),
    CandidateAlignment,
    ArithmeticOverflow,
    RegretArithmetic,
}

impl fmt::Display for FeaturePolicyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Static(error) => error.fmt(formatter),
            Self::Corpus(error) => error.fmt(formatter),
            Self::CandidateAlignment => write!(formatter, "feature-policy candidates do not align"),
            Self::ArithmeticOverflow => write!(formatter, "feature-policy loss sum overflowed"),
            Self::RegretArithmetic => write!(formatter, "feature-policy regret arithmetic failed"),
        }
    }
}

impl Error for FeaturePolicyError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Static(error) => Some(error),
            Self::Corpus(error) => Some(error),
            _ => None,
        }
    }
}

impl From<StaticPolicyError> for FeaturePolicyError {
    fn from(error: StaticPolicyError) -> Self {
        Self::Static(error)
    }
}

impl From<ViewCorpusError> for FeaturePolicyError {
    fn from(error: ViewCorpusError) -> Self {
        Self::Corpus(error)
    }
}

/// Extracts the pre-outcome row/plane operation-count feature.
#[must_use]
pub fn extract_view_access_features<const DIMENSIONS: usize>(
    operations: &[StateViewOperation<DIMENSIONS>],
) -> ViewAccessFeatures {
    let mut features = ViewAccessFeatures {
        row_operations: 0,
        plane_operations: 0,
    };
    for operation in operations {
        match operation {
            StateViewOperation::ReadRow { .. } | StateViewOperation::ReplaceRow { .. } => {
                features.row_operations += 1;
            }
            StateViewOperation::ReadPlane { .. } | StateViewOperation::ReplacePlane { .. } => {
                features.plane_operations += 1;
            }
        }
    }
    features
}

/// Trains one key per observed access class and evaluates holdout decisions.
///
/// # Errors
///
/// Reuses the static loss and split gates, then fails the complete result on
/// corpus analysis, key alignment, or checked arithmetic errors.
pub fn evaluate_feature_view_policy_holdout<const ITEMS: usize, const DIMENSIONS: usize>(
    training: &ViewTraceCorpus<ITEMS, DIMENSIONS>,
    test: &ViewTraceCorpus<ITEMS, DIMENSIONS>,
    loss_terms: &[ViewLossTerm],
) -> Result<FeaturePolicyHoldout, FeaturePolicyError> {
    validate_loss(loss_terms)?;
    validate_split(training, test)?;
    let static_baseline = evaluate_static_view_policy_holdout(training, test, loss_terms)?;
    let class_models = train_class_models(training, loss_terms, &static_baseline)?;
    let test_evaluation = evaluate_test_classes(test, loss_terms, &class_models)?;
    let class_oracle_regret = test_evaluation
        .selected_loss
        .checked_sub(test_evaluation.class_oracle_loss)
        .ok_or(FeaturePolicyError::RegretArithmetic)?;
    let per_trace_oracle_regret = test_evaluation
        .selected_loss
        .checked_sub(test_evaluation.per_trace_oracle_loss)
        .ok_or(FeaturePolicyError::RegretArithmetic)?;
    Ok(FeaturePolicyHoldout {
        static_baseline,
        class_models,
        test_decisions: test_evaluation.decisions,
        class_oracles: test_evaluation.class_oracles,
        selected_test_loss: test_evaluation.selected_loss,
        class_oracle_loss: test_evaluation.class_oracle_loss,
        class_oracle_regret,
        per_trace_oracle_loss: test_evaluation.per_trace_oracle_loss,
        per_trace_oracle_regret,
    })
}

fn train_class_models<const ITEMS: usize, const DIMENSIONS: usize>(
    training: &ViewTraceCorpus<ITEMS, DIMENSIONS>,
    loss_terms: &[ViewLossTerm],
    static_baseline: &StaticPolicyHoldout,
) -> Result<Vec<FeatureClassModel>, FeaturePolicyError> {
    let mut training_groups: [Vec<ViewTraceRecord<ITEMS, DIMENSIONS>>; 3] =
        array::from_fn(|_| Vec::new());
    for record in training.records() {
        let class = extract_view_access_features(record.operations()).class();
        training_groups[class.index()].push(record.clone());
    }

    let mut class_models = Vec::with_capacity(3);
    for class in ViewAccessClass::ALL {
        let records = &training_groups[class.index()];
        if records.is_empty() {
            class_models.push(FeatureClassModel {
                class,
                training_trace_count: 0,
                minimizers: static_baseline.training_minimizers.clone(),
                selected_key: static_baseline.selected_key,
                minimum_training_loss: None,
                global_static_fallback: true,
            });
        } else {
            let selection = analyze_records(
                &format!("{}#train-{class:?}", training.corpus_id()),
                records,
                loss_terms,
            )?;
            class_models.push(FeatureClassModel {
                class,
                training_trace_count: records.len(),
                minimizers: selection.minimizers,
                selected_key: selection.selected_key,
                minimum_training_loss: Some(selection.minimum_loss),
                global_static_fallback: false,
            });
        }
    }
    Ok(class_models)
}

struct TestClassEvaluation {
    decisions: Vec<FeatureTraceDecision>,
    class_oracles: Vec<FeatureClassOracle>,
    selected_loss: u128,
    class_oracle_loss: u128,
    per_trace_oracle_loss: u128,
}

fn evaluate_test_classes<const ITEMS: usize, const DIMENSIONS: usize>(
    test: &ViewTraceCorpus<ITEMS, DIMENSIONS>,
    loss_terms: &[ViewLossTerm],
    class_models: &[FeatureClassModel],
) -> Result<TestClassEvaluation, FeaturePolicyError> {
    let mut test_groups: [Vec<ViewTraceRecord<ITEMS, DIMENSIONS>>; 3] =
        array::from_fn(|_| Vec::new());
    let mut test_decisions = Vec::with_capacity(test.records().len());
    let mut selected_test_loss = 0_u128;
    let mut per_trace_oracle_loss = 0_u128;
    for record in test.records() {
        let features = extract_view_access_features(record.operations());
        let class = features.class();
        test_groups[class.index()].push(record.clone());
        let model = &class_models[class.index()];
        let selection = analyze_records(
            &format!("{}#trace-{}", test.corpus_id(), record.trace_id()),
            std::slice::from_ref(record),
            loss_terms,
        )?;
        let selected_loss = selection
            .candidates
            .iter()
            .find(|candidate| candidate.key == model.selected_key)
            .ok_or(FeaturePolicyError::CandidateAlignment)?
            .loss;
        selected_test_loss = checked_add(selected_test_loss, selected_loss)?;
        per_trace_oracle_loss = checked_add(per_trace_oracle_loss, selection.minimum_loss)?;
        test_decisions.push(FeatureTraceDecision {
            trace_id: record.trace_id().to_owned(),
            features,
            class,
            selected_key: model.selected_key,
            used_global_static_fallback: model.global_static_fallback,
            selected_loss,
            per_trace_oracle_loss: selection.minimum_loss,
        });
    }

    let mut class_oracles = Vec::new();
    let mut class_oracle_loss = 0_u128;
    for class in ViewAccessClass::ALL {
        let records = &test_groups[class.index()];
        if !records.is_empty() {
            let selection = analyze_records(
                &format!("{}#test-{class:?}", test.corpus_id()),
                records,
                loss_terms,
            )?;
            class_oracle_loss = checked_add(class_oracle_loss, selection.minimum_loss)?;
            class_oracles.push(FeatureClassOracle {
                class,
                test_trace_count: records.len(),
                minimizers: selection.minimizers,
                minimum_test_loss: selection.minimum_loss,
            });
        }
    }
    Ok(TestClassEvaluation {
        decisions: test_decisions,
        class_oracles,
        selected_loss: selected_test_loss,
        class_oracle_loss,
        per_trace_oracle_loss,
    })
}

#[derive(Clone, Copy)]
struct CandidateLoss {
    key: ViewPolicyKey,
    loss: u128,
}

struct GroupSelection {
    candidates: Vec<CandidateLoss>,
    minimizers: Vec<ViewPolicyKey>,
    selected_key: ViewPolicyKey,
    minimum_loss: u128,
}

fn analyze_records<const ITEMS: usize, const DIMENSIONS: usize>(
    corpus_id: &str,
    records: &[ViewTraceRecord<ITEMS, DIMENSIONS>],
    loss_terms: &[ViewLossTerm],
) -> Result<GroupSelection, FeaturePolicyError> {
    let corpus = ViewTraceCorpus::new(corpus_id, 1, records.to_vec())?;
    let objectives: Vec<_> = loss_terms
        .iter()
        .map(|term| ViewObjective {
            metric: term.metric,
            direction: OptimizationDirection::Minimize,
        })
        .collect();
    let analysis = analyze_view_trace_corpus(&corpus, &objectives)?;
    let candidates: Vec<_> = analysis
        .candidates
        .iter()
        .map(|candidate| {
            Ok(CandidateLoss {
                key: candidate.key,
                loss: weighted_loss(&candidate.totals, loss_terms)?,
            })
        })
        .collect::<Result<_, StaticPolicyError>>()?;
    let minimum_loss = candidates
        .iter()
        .map(|candidate| candidate.loss)
        .min()
        .ok_or(FeaturePolicyError::CandidateAlignment)?;
    let minimizers: Vec<_> = candidates
        .iter()
        .filter(|candidate| candidate.loss == minimum_loss)
        .map(|candidate| candidate.key)
        .collect();
    let selected_key = *minimizers
        .first()
        .ok_or(FeaturePolicyError::CandidateAlignment)?;
    Ok(GroupSelection {
        candidates,
        minimizers,
        selected_key,
        minimum_loss,
    })
}

fn checked_add(left: u128, right: u128) -> Result<u128, FeaturePolicyError> {
    left.checked_add(right)
        .ok_or(FeaturePolicyError::ArithmeticOverflow)
}
