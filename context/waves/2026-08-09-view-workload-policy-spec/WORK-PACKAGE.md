# WP-SQ-037: view workload and replacement-policy specification

## Objective

Define reproducible access families and a complete unweighted orientation,
capacity, and LRU/FIFO bakeoff matrix.

## In scope

- cold deterministic scans, hot sets, mixed views, invalidation, and phase
  shift programs;
- explicit LRU and FIFO ordering;
- both orientations and every legal complete-slice capacity;
- eager semantic controls, exact event vectors, and retained null results.

## Out of scope

- Rust implementation;
- weighted ranking or automatic policy selection;
- random, LFU, adaptive, or learned replacement;
- real workload claims or wall-clock benchmarking;
- concurrency, atomicity, persistence, crash consistency, device, physical,
  security, reduced-defect, or novelty claims.

## Exit gate

- workload programs and validation are unambiguous;
- LRU and FIFO differ only in declared refresh behavior;
- comparisons retain full unweighted vectors;
- no unresolved critical or major role finding.
