# WP-SQ-028: multidimensional state matrix reference

## Objective

Implement the WP-SQ-027 semantics in Rust and establish deterministic behavior
across item rows, scalar tables, and dimension-plane views.

## In scope

- positive `StateMatrix<I,D>` shapes and exact capacity;
- guarded set, clear, and toggle effects;
- allow-all, required-mask, and allowed-state constraints;
- single-item and selected snapshot transitions;
- scalar-table and dimension-plane round trips and reductions;
- directed Boolean existential propagation;
- snapshot and validated explicit in-place schedules;
- unweighted logical trace fields;
- exhaustive small-state and control-view tests.

## Out of scope

- independently optimized packed-row, bitset/SIMD, or sparse storage engines;
- general transition tables, temporal logic, or model checking;
- concurrency, distributed transactions, or whole-matrix atomicity;
- physical, performance, reliability-rate, reduced-defect, or novelty claims.

## Exit gate

- invalid rules, shapes, indexes, constraints, and schedules fail explicitly;
- failed transitions and invalid schedules preserve input;
- all 4,096 four-item, three-dimension states round-trip through every view;
- small local transition semantics are exhaustive;
- snapshot/in-place schedule divergence has an intentional witness;
- strict Rust, repository, and role gates pass.
