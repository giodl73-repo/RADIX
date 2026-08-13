# WP-SQ-046: feature-conditioned view-policy holdout reference

## Objective

Implement operation-mix class policies, explicit unseen-class fallback, and
static/class/per-trace holdout comparisons.

## In scope

- pre-replay row/plane operation counts and three exact classes;
- one empirical-risk key per observed class with all ties;
- global static fallback for missing classes;
- complete static baseline, per-trace decisions, and oracle regret;
- mixed-class repair and unseen-class failure controls.

## Out of scope

- learned thresholds or outcome-dependent features;
- online/per-operation switching and overhead;
- independence, representativeness, sourced weights, uncertainty;
- runtime, hardware, physical, security, reduced-defect, novelty.

## Exit gate

- feature invariance and class boundaries pass;
- static validation and split custody remain unchanged;
- observed-class mixture improves over static without beating oracles;
- missing-class fallback reproduces the static negative result;
- all Rust, repository, and role gates pass.
