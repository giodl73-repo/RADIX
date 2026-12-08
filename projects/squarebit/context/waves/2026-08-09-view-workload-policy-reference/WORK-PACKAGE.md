# WP-SQ-038: view workload and replacement-policy reference

## Objective

Implement the frozen workload families, explicit deterministic LRU/FIFO
replacement, and the complete unweighted candidate matrix.

## In scope

- additive explicit replacement API with legacy LRU compatibility;
- seven cold deterministic workload families;
- both orientations, both policies, and every legal capacity;
- exact eager equivalence, divergence, tie, invalidation, and scan controls;
- retained full event vectors without a selected winner.

## Out of scope

- a scalar score, Pareto declaration, or automatic selector;
- random, LFU, adaptive, or learned replacement;
- representative external traces or wall-clock benchmarking;
- concurrency, atomicity, persistence, crash consistency, device, physical,
  instruction, security, reduced-defect, or novelty claims.

## Exit gate

- legacy API equals explicit LRU;
- LRU and FIFO exact divergence and tie fixtures pass;
- every generated candidate equals eager semantics;
- invalid generators return no partial program;
- all Rust, repository, and role gates pass.
