//! Ordered overhead assessment for feature-conditioned policy deployment.

use crate::{FeaturePolicyHoldout, ViewPolicyKey};
use std::error::Error;
use std::fmt;

/// Abstract nonnegative overhead coefficients in the holdout loss unit.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FeatureDeploymentCosts {
    pub classification_per_trace: u128,
    pub orientation_change: u128,
    pub replacement_change: u128,
    pub capacity_change: u128,
}

/// One ordered transition from the currently deployed key to a trace decision.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeatureTransitionStep {
    pub trace_id: String,
    pub from: ViewPolicyKey,
    pub to: ViewPolicyKey,
    pub orientation_changed: bool,
    pub replacement_changed: bool,
    pub capacity_changed: bool,
    pub classification_charge: u128,
    pub orientation_charge: u128,
    pub replacement_charge: u128,
    pub capacity_charge: u128,
}

/// Exact adjusted comparison with the fixed static baseline.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeploymentComparison {
    FeatureBetter { by: u128 },
    Tie,
    FeatureWorse { by: u128 },
}

/// Complete ordered transition counts, charges, and adjusted loss.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FeatureSwitchingAssessment {
    pub costs: FeatureDeploymentCosts,
    pub initial_key: ViewPolicyKey,
    pub trace_count: usize,
    pub orientation_changes: u128,
    pub replacement_changes: u128,
    pub capacity_changes: u128,
    pub classification_charge: u128,
    pub orientation_charge: u128,
    pub replacement_charge: u128,
    pub capacity_charge: u128,
    pub logical_feature_loss: u128,
    pub feature_deployment_loss: u128,
    pub static_deployment_loss: u128,
    pub comparison: DeploymentComparison,
    pub transitions: Vec<FeatureTransitionStep>,
}

/// Inconsistent feature output or checked overhead arithmetic failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FeatureSwitchingError {
    InconsistentFeatureLoss,
    UnknownDecisionKey,
    ArithmeticOverflow,
}

impl fmt::Display for FeatureSwitchingError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InconsistentFeatureLoss => {
                write!(
                    formatter,
                    "feature trace losses do not match aggregate loss"
                )
            }
            Self::UnknownDecisionKey => {
                write!(
                    formatter,
                    "feature decision key is outside the candidate matrix"
                )
            }
            Self::ArithmeticOverflow => {
                write!(formatter, "feature switching arithmetic overflowed")
            }
        }
    }
}

impl Error for FeatureSwitchingError {}

struct TransitionSummary {
    orientation_changes: u128,
    replacement_changes: u128,
    capacity_changes: u128,
    transitions: Vec<FeatureTransitionStep>,
}

/// Charges ordered feature classification and key-component transitions.
///
/// # Errors
///
/// Fails if per-trace logical losses disagree with the aggregate feature result
/// or if any count, product, sum, or comparison magnitude overflows.
pub fn assess_feature_policy_switching(
    holdout: &FeaturePolicyHoldout,
    costs: FeatureDeploymentCosts,
) -> Result<FeatureSwitchingAssessment, FeatureSwitchingError> {
    let logical_sum = holdout
        .test_decisions
        .iter()
        .try_fold(0_u128, |sum, decision| {
            checked_add(sum, decision.selected_loss)
        })?;
    if logical_sum != holdout.selected_test_loss {
        return Err(FeatureSwitchingError::InconsistentFeatureLoss);
    }

    let initial_key = holdout.static_baseline.selected_key;
    let transition_summary = summarize_transitions(holdout, costs, initial_key)?;

    let trace_count = u128::try_from(holdout.test_decisions.len())
        .map_err(|_| FeatureSwitchingError::ArithmeticOverflow)?;
    let classification_charge = checked_mul(trace_count, costs.classification_per_trace)?;
    let orientation_charge = checked_mul(
        transition_summary.orientation_changes,
        costs.orientation_change,
    )?;
    let replacement_charge = checked_mul(
        transition_summary.replacement_changes,
        costs.replacement_change,
    )?;
    let capacity_charge = checked_mul(transition_summary.capacity_changes, costs.capacity_change)?;
    let feature_deployment_loss = [
        holdout.selected_test_loss,
        classification_charge,
        orientation_charge,
        replacement_charge,
        capacity_charge,
    ]
    .into_iter()
    .try_fold(0_u128, checked_add)?;
    let static_deployment_loss = holdout.static_baseline.selected_test_loss;
    let comparison = match feature_deployment_loss.cmp(&static_deployment_loss) {
        std::cmp::Ordering::Less => DeploymentComparison::FeatureBetter {
            by: static_deployment_loss
                .checked_sub(feature_deployment_loss)
                .ok_or(FeatureSwitchingError::ArithmeticOverflow)?,
        },
        std::cmp::Ordering::Greater => DeploymentComparison::FeatureWorse {
            by: feature_deployment_loss
                .checked_sub(static_deployment_loss)
                .ok_or(FeatureSwitchingError::ArithmeticOverflow)?,
        },
        std::cmp::Ordering::Equal => DeploymentComparison::Tie,
    };
    Ok(FeatureSwitchingAssessment {
        costs,
        initial_key,
        trace_count: holdout.test_decisions.len(),
        orientation_changes: transition_summary.orientation_changes,
        replacement_changes: transition_summary.replacement_changes,
        capacity_changes: transition_summary.capacity_changes,
        classification_charge,
        orientation_charge,
        replacement_charge,
        capacity_charge,
        logical_feature_loss: holdout.selected_test_loss,
        feature_deployment_loss,
        static_deployment_loss,
        comparison,
        transitions: transition_summary.transitions,
    })
}

fn summarize_transitions(
    holdout: &FeaturePolicyHoldout,
    costs: FeatureDeploymentCosts,
    initial_key: ViewPolicyKey,
) -> Result<TransitionSummary, FeatureSwitchingError> {
    let mut current = initial_key;
    let mut orientation_total = 0_u128;
    let mut replacement_total = 0_u128;
    let mut capacity_total = 0_u128;
    let mut transitions = Vec::with_capacity(holdout.test_decisions.len());
    for decision in &holdout.test_decisions {
        if !holdout
            .static_baseline
            .candidates
            .iter()
            .any(|candidate| candidate.key == decision.selected_key)
        {
            return Err(FeatureSwitchingError::UnknownDecisionKey);
        }
        let orientation_changed = current.orientation != decision.selected_key.orientation;
        let replacement_changed =
            current.replacement_policy != decision.selected_key.replacement_policy;
        let capacity_changed = current.capacity_slices != decision.selected_key.capacity_slices;
        orientation_total = checked_add(orientation_total, u128::from(orientation_changed))?;
        replacement_total = checked_add(replacement_total, u128::from(replacement_changed))?;
        capacity_total = checked_add(capacity_total, u128::from(capacity_changed))?;
        transitions.push(FeatureTransitionStep {
            trace_id: decision.trace_id.clone(),
            from: current,
            to: decision.selected_key,
            orientation_changed,
            replacement_changed,
            capacity_changed,
            classification_charge: costs.classification_per_trace,
            orientation_charge: u128::from(orientation_changed) * costs.orientation_change,
            replacement_charge: u128::from(replacement_changed) * costs.replacement_change,
            capacity_charge: u128::from(capacity_changed) * costs.capacity_change,
        });
        current = decision.selected_key;
    }
    Ok(TransitionSummary {
        orientation_changes: orientation_total,
        replacement_changes: replacement_total,
        capacity_changes: capacity_total,
        transitions,
    })
}

fn checked_add(left: u128, right: u128) -> Result<u128, FeatureSwitchingError> {
    left.checked_add(right)
        .ok_or(FeatureSwitchingError::ArithmeticOverflow)
}

fn checked_mul(left: u128, right: u128) -> Result<u128, FeatureSwitchingError> {
    left.checked_mul(right)
        .ok_or(FeatureSwitchingError::ArithmeticOverflow)
}
