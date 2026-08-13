# WP-SQ-040: view trace corpus and Pareto reference

## Objective

Implement typed corpus custody, arbitrary-program replay, exact aggregation,
and conditional explicit-objective Pareto frontiers.

## In scope

- schema-v1 in-memory corpus and validated trace constructors;
- synthetic, captured, and transcribed custody labels;
- arbitrary-program full candidate matrices with eager equivalence;
- checked totals across ordered unique metric/direction objectives;
- strict dominance, ties, deterministic frontier order, and record-order
  invariance.

## Out of scope

- file parsing/serialization, digests, source authentication;
- representative external corpus claims;
- rank, weights, prediction, recommendation, or automatic selection;
- runtime, hardware, physical, atomicity, persistence, security, reduced-defect,
  or novelty claims.

## Exit gate

- invalid custody, programs, and objectives return no analysis;
- arbitrary-program and generated-workload bakeoffs agree exactly;
- every candidate agrees with eager semantics;
- minimize/maximize, strict dominance, equal ties, aggregation, and order
  invariance have exact controls;
- all Rust, repository, and role gates pass.
