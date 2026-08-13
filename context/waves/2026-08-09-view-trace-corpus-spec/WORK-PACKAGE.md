# WP-SQ-039: view trace corpus and Pareto specification

## Objective

Define fail-closed trace custody, arbitrary-program replay, exact objective
aggregation, and conditional Pareto-frontier semantics.

## In scope

- schema-v1 corpus and unique trace records;
- synthetic/captured/transcribed origin labels and source locators;
- both orientations, LRU/FIFO, and every legal capacity;
- explicit metric/direction objectives and exact `u128` totals;
- strict dominance, ties, deterministic frontier order, and eager controls.

## Out of scope

- Rust implementation;
- file serialization, network ingestion, or source authentication;
- weights, ranks, recommendation, prediction, or automatic selection;
- corpus representativeness or external performance claims;
- runtime, hardware, physical, atomicity, persistence, security, reduced-defect,
  or novelty claims.

## Exit gate

- custody validation and failure atomicity are unambiguous;
- every objective direction is explicit;
- Pareto membership cannot be read as a universal winner;
- no unresolved critical or major role finding.
