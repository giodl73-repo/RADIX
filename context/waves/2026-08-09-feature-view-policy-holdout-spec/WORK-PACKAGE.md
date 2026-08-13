# WP-SQ-045: feature-conditioned view-policy holdout specification

## Objective

Define pre-outcome access classes, per-class training, global fallback, and
static/class/per-trace holdout comparisons.

## In scope

- row/plane operation-count feature and three deterministic classes;
- same loss and split custody as the static baseline;
- all class minimizers and explicit unseen-class fallback;
- per-trace decisions and checked aggregate oracle regrets;
- mixed-class improvement and unseen-class failure controls.

## Out of scope

- Rust implementation;
- learned feature thresholds or candidate-outcome features;
- online/per-operation switching and its overhead;
- independence, representativeness, sourced weights, uncertainty;
- runtime, hardware, physical, security, reduced-defect, novelty.

## Exit gate

- feature cannot see candidate/test outcomes;
- fallback and oracle semantics are explicit;
- success and unseen-class failure are both required;
- no unresolved critical or major role finding.
