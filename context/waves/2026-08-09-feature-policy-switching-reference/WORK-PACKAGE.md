# WP-SQ-048: feature-policy switching overhead reference

## Objective

Implement ordered classification and component-transition charges with exact
static comparison and break-even sensitivity.

## In scope

- initial global-static key and ordered feature decisions;
- separate orientation, replacement, and capacity transition details;
- per-trace classification charge;
- checked adjusted loss and better/tie/worse magnitude;
- zero, break-even, reordered, multi-component, fallback, and overflow controls.

## Out of scope

- measured/sourced overhead coefficients;
- migration, state conversion, concurrency, persistence, optimal scheduling;
- runtime, hardware, physical, security, reduced-defect, novelty.

## Exit gate

- logical loss and every charge remain separately visible;
- exact break-even and order-dependent reversal pass;
- fallback overhead remains a negative result;
- all Rust, repository, and role gates pass.
