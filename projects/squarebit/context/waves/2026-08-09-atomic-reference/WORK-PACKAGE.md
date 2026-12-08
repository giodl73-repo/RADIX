# WP-SQ-009: Packed atomic reference

## Objective

Implement the Squarebit atomicity contract in Rust using an ordinary packed
atomic word, so future native proposals face a correct and instrumented CAS
baseline.

## In scope

- coherent load and store with validated ordering;
- full-state strong compare-and-exchange;
- `XCHG.X.IF.Y` and `XCHG.Y.IF.X`;
- `FLIP.X.IF.Y` and `FLIP.Y.IF.X`;
- coherent success and failure results;
- CAS observation, attempt, and retry counts;
- transition-table, ordering, contention, and no-torn-state tests.

## Out of scope

- native Squarebit hardware or an ideal single-operation cost;
- whole-Squareword atomicity;
- formal model checking of arbitrary histories;
- wait-free or fairness guarantees;
- device energy, area, timing, or fault results.

## Exit gate

- every four-state sequential guarded transition is tested;
- invalid Rust ordering pairs return typed errors rather than panic;
- release/acquire publication and concurrent guarded flips pass;
- full-state reads never observe the forbidden torn states in the stress case;
- strict Rust, repository, and role gates pass.
