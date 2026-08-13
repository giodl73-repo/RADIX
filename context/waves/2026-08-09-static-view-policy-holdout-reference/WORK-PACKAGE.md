# WP-SQ-044: static view-policy holdout reference

## Objective

Implement one fixed policy selected on training loss and evaluated unchanged
against the best fixed holdout policy.

## In scope

- unique positive integer loss weights over minimized event metrics;
- direct corpus/trace/source leakage rejection;
- every train/test candidate loss and all minimizer ties;
- deterministic first-minimizer deployment control;
- checked best-fixed-policy test regret;
- matched zero-regret and shifted positive-regret synthetic controls.

## Out of scope

- proof of statistical independence or representativeness;
- sourced physical weights, normalization, or uncertainty;
- features, per-trace, adaptive, online, or cross-validated selection;
- runtime, hardware, physical, security, reduced-defect, novelty.

## Exit gate

- invalid loss and direct leakage fail before replay;
- all keys, ties, denominators, and arithmetic remain exact;
- matched control reaches zero regret;
- row/plane shift retains positive regret as a negative result;
- all Rust, repository, and role gates pass.
