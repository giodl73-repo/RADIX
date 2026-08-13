# WP-SQ-029: state lowering bakeoff specification

## Objective

Define two opposing state workloads and independent storage controls before
implementing or comparing them.

## In scope

- packed-row, bit-plane, scalar-cell, and sparse-plane lowerings;
- graph frontier/visited/blocked snapshot round;
- workflow present/claimed/complete/failed claim transition;
- conversion boundary and unweighted event accounting;
- bounded exhaustive verification plan.

## Out of scope

- Rust kernel implementation;
- wall-clock benchmarking or compiler-generated instruction claims;
- packed or sparse adjacency controls;
- concurrent or physical atomicity;
- device, performance, reduced-defect, capacity, or novelty claims.

## Exit gate

- kernels have exact equations and invariants;
- measured and excluded work is explicit;
- all four lowerings are independent during the measured kernel;
- exhaustive bounds are feasible;
- no unresolved critical or major role finding.
