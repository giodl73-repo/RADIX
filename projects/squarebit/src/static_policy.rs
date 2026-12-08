//! Explicit-loss static view-policy selection and disjoint holdout evaluation.

use crate::{
    analyze_view_trace_corpus, OptimizationDirection, ViewCorpusError, ViewCostMetric,
    ViewObjective, ViewPolicyKey, ViewTraceCorpus,
};
use std::error::Error;
use std::fmt;

/// One positive integer weight over a minimized model-event metric.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ViewLossTerm {
    pub metric: ViewCostMetric,
    pub weight: u128,
}

/// Exact train/test loss for one fixed candidate key.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct StaticPolicyCandidateLoss {
    pub key: ViewPolicyKey,
    pub training_loss: u128,
    pub test_loss: u128,
}

/// Complete static selection and fixed-policy holdout result.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StaticPolicyHoldout {
    pub training_corpus_id: String,
    pub test_corpus_id: String,
    pub training_trace_count: usize,
    pub test_trace_count: usize,
    pub training_operations: u128,
    pub test_operations: u128,
    pub loss_terms: Vec<ViewLossTerm>,
    pub candidates: Vec<StaticPolicyCandidateLoss>,
    pub training_minimizers: Vec<ViewPolicyKey>,
    pub selected_key: ViewPolicyKey,
    pub selected_training_loss: u128,
    pub selected_test_loss: u128,
    pub test_minimizers: Vec<ViewPolicyKey>,
    pub minimum_test_loss: u128,
    pub test_regret: u128,
}

/// Invalid loss, direct split leakage, analysis, alignment, or arithmetic.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum StaticPolicyError {
    EmptyLoss,
    ZeroWeight { metric: ViewCostMetric },
    DuplicateMetric { metric: ViewCostMetric },
    RewardMetricRequiresTransform { metric: ViewCostMetric },
    SameCorpusId { corpus_id: String },
    TraceIdOverlap { trace_id: String },
    SourceLocatorOverlap { source_locator: String },
    Analysis(ViewCorpusError),
    CandidateAlignment,
    LossOverflow { metric: ViewCostMetric },
    RegretArithmetic,
}

impl fmt::Display for StaticPolicyError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyLoss => write!(formatter, "static policy loss must be nonempty"),
            Self::ZeroWeight { metric } => {
                write!(formatter, "static policy metric {metric:?} has zero weight")
            }
            Self::DuplicateMetric { metric } => {
                write!(formatter, "static policy metric {metric:?} is duplicated")
            }
            Self::RewardMetricRequiresTransform { metric } => write!(
                formatter,
                "reward-like metric {metric:?} requires an explicit loss transform"
            ),
            Self::SameCorpusId { corpus_id } => {
                write!(
                    formatter,
                    "training and test corpus IDs both equal {corpus_id:?}"
                )
            }
            Self::TraceIdOverlap { trace_id } => {
                write!(formatter, "training and test share trace ID {trace_id:?}")
            }
            Self::SourceLocatorOverlap { source_locator } => write!(
                formatter,
                "training and test share source locator {source_locator:?}"
            ),
            Self::Analysis(error) => error.fmt(formatter),
            Self::CandidateAlignment => {
                write!(formatter, "training and test candidate keys do not align")
            }
            Self::LossOverflow { metric } => {
                write!(formatter, "weighted loss overflowed at metric {metric:?}")
            }
            Self::RegretArithmetic => write!(formatter, "test regret arithmetic failed"),
        }
    }
}

impl Error for StaticPolicyError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Analysis(error) => Some(error),
            _ => None,
        }
    }
}

impl From<ViewCorpusError> for StaticPolicyError {
    fn from(error: ViewCorpusError) -> Self {
        Self::Analysis(error)
    }
}

/// Selects one fixed policy on training data and evaluates it unchanged on test data.
///
/// # Errors
///
/// Rejects invalid loss terms or direct corpus/trace/source overlap before
/// replay, and fails the complete result on analysis, alignment, or checked
/// arithmetic errors.
pub fn evaluate_static_view_policy_holdout<const ITEMS: usize, const DIMENSIONS: usize>(
    training: &ViewTraceCorpus<ITEMS, DIMENSIONS>,
    test: &ViewTraceCorpus<ITEMS, DIMENSIONS>,
    loss_terms: &[ViewLossTerm],
) -> Result<StaticPolicyHoldout, StaticPolicyError> {
    validate_loss(loss_terms)?;
    validate_split(training, test)?;
    let objectives: Vec<_> = loss_terms
        .iter()
        .map(|term| ViewObjective {
            metric: term.metric,
            direction: OptimizationDirection::Minimize,
        })
        .collect();
    let training_analysis = analyze_view_trace_corpus(training, &objectives)?;
    let test_analysis = analyze_view_trace_corpus(test, &objectives)?;
    if training_analysis.candidates.len() != test_analysis.candidates.len() {
        return Err(StaticPolicyError::CandidateAlignment);
    }

    let mut candidates = Vec::with_capacity(training_analysis.candidates.len());
    for (training_candidate, test_candidate) in training_analysis
        .candidates
        .iter()
        .zip(&test_analysis.candidates)
    {
        if training_candidate.key != test_candidate.key {
            return Err(StaticPolicyError::CandidateAlignment);
        }
        candidates.push(StaticPolicyCandidateLoss {
            key: training_candidate.key,
            training_loss: weighted_loss(&training_candidate.totals, loss_terms)?,
            test_loss: weighted_loss(&test_candidate.totals, loss_terms)?,
        });
    }

    let selected_training_loss = candidates
        .iter()
        .map(|candidate| candidate.training_loss)
        .min()
        .ok_or(StaticPolicyError::CandidateAlignment)?;
    let training_minimizers: Vec<_> = candidates
        .iter()
        .filter(|candidate| candidate.training_loss == selected_training_loss)
        .map(|candidate| candidate.key)
        .collect();
    let selected_key = *training_minimizers
        .first()
        .ok_or(StaticPolicyError::CandidateAlignment)?;
    let selected_test_loss = candidates
        .iter()
        .find(|candidate| candidate.key == selected_key)
        .ok_or(StaticPolicyError::CandidateAlignment)?
        .test_loss;

    let minimum_test_loss = candidates
        .iter()
        .map(|candidate| candidate.test_loss)
        .min()
        .ok_or(StaticPolicyError::CandidateAlignment)?;
    let test_minimizers = candidates
        .iter()
        .filter(|candidate| candidate.test_loss == minimum_test_loss)
        .map(|candidate| candidate.key)
        .collect();
    let test_regret = selected_test_loss
        .checked_sub(minimum_test_loss)
        .ok_or(StaticPolicyError::RegretArithmetic)?;

    Ok(StaticPolicyHoldout {
        training_corpus_id: training.corpus_id().to_owned(),
        test_corpus_id: test.corpus_id().to_owned(),
        training_trace_count: training.records().len(),
        test_trace_count: test.records().len(),
        training_operations: training_analysis.total_operations,
        test_operations: test_analysis.total_operations,
        loss_terms: loss_terms.to_vec(),
        candidates,
        training_minimizers,
        selected_key,
        selected_training_loss,
        selected_test_loss,
        test_minimizers,
        minimum_test_loss,
        test_regret,
    })
}

pub(crate) fn validate_loss(loss_terms: &[ViewLossTerm]) -> Result<(), StaticPolicyError> {
    if loss_terms.is_empty() {
        return Err(StaticPolicyError::EmptyLoss);
    }
    for (index, term) in loss_terms.iter().copied().enumerate() {
        if term.weight == 0 {
            return Err(StaticPolicyError::ZeroWeight {
                metric: term.metric,
            });
        }
        if term.metric == ViewCostMetric::CacheHits {
            return Err(StaticPolicyError::RewardMetricRequiresTransform {
                metric: term.metric,
            });
        }
        if loss_terms[..index]
            .iter()
            .any(|prior| prior.metric == term.metric)
        {
            return Err(StaticPolicyError::DuplicateMetric {
                metric: term.metric,
            });
        }
    }
    Ok(())
}

pub(crate) fn validate_split<const ITEMS: usize, const DIMENSIONS: usize>(
    training: &ViewTraceCorpus<ITEMS, DIMENSIONS>,
    test: &ViewTraceCorpus<ITEMS, DIMENSIONS>,
) -> Result<(), StaticPolicyError> {
    if training.corpus_id() == test.corpus_id() {
        return Err(StaticPolicyError::SameCorpusId {
            corpus_id: training.corpus_id().to_owned(),
        });
    }
    for training_record in training.records() {
        for test_record in test.records() {
            if training_record.trace_id() == test_record.trace_id() {
                return Err(StaticPolicyError::TraceIdOverlap {
                    trace_id: training_record.trace_id().to_owned(),
                });
            }
            if training_record.source_locator() == test_record.source_locator() {
                return Err(StaticPolicyError::SourceLocatorOverlap {
                    source_locator: training_record.source_locator().to_owned(),
                });
            }
        }
    }
    Ok(())
}

pub(crate) fn weighted_loss(
    totals: &[u128],
    terms: &[ViewLossTerm],
) -> Result<u128, StaticPolicyError> {
    if totals.len() != terms.len() {
        return Err(StaticPolicyError::CandidateAlignment);
    }
    totals
        .iter()
        .zip(terms)
        .try_fold(0_u128, |loss, (total, term)| {
            let weighted =
                total
                    .checked_mul(term.weight)
                    .ok_or(StaticPolicyError::LossOverflow {
                        metric: term.metric,
                    })?;
            loss.checked_add(weighted)
                .ok_or(StaticPolicyError::LossOverflow {
                    metric: term.metric,
                })
        })
}
