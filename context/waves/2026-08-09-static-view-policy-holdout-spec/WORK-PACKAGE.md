# WP-SQ-043: static view-policy holdout specification

## Objective

Define explicit weighted loss, direct leakage controls, complete tie handling,
static training selection, holdout evaluation, and fixed-policy regret.

## In scope

- one fixed policy key selected from the complete candidate matrix;
- disjoint corpus IDs, trace IDs, and source locators;
- positive checked `u128` weights over unique minimized event metrics;
- all train/test candidate losses, minimizer sets, deterministic tie-break;
- matched and row/plane-shift synthetic controls.

## Out of scope

- Rust implementation;
- proof of statistical independence or corpus representativeness;
- sourced physical weights or normalization;
- features, per-trace, adaptive, online, or cross-validated selection;
- uncertainty, runtime, hardware, physical, security, reduced-defect, novelty.

## Exit gate

- loss and denominators are explicit;
- leakage, ties, arithmetic, and oracle semantics are unambiguous;
- distribution-shift failure is a required retained result;
- no unresolved critical or major role finding.
