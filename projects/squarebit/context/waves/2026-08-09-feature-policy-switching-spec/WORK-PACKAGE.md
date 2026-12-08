# WP-SQ-047: feature-policy switching overhead specification

## Objective

Define ordered deployment, component transition counts, declared coefficients,
checked adjusted loss, and exact static comparison.

## In scope

- initial static key and ordered test decisions;
- per-trace classification plus orientation/replacement/capacity changes;
- better/tie/worse magnitude and break-even controls;
- record-order and fallback negative controls.

## Out of scope

- Rust implementation;
- measured or sourced overhead coefficients;
- cache migration/state-conversion semantics, concurrency, persistence;
- optimal scheduling, runtime, hardware, physical, security, novelty.

## Exit gate

- no component cost is silently merged;
- initial transition and ordering are explicit;
- break-even and negative controls are mandatory;
- no unresolved critical or major role finding.
