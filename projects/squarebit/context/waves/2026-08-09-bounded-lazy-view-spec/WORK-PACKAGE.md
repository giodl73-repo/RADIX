# WP-SQ-035: bounded lazy view specification

## Objective

Define finite secondary-slice capacity, deterministic LRU replacement, and
phase-locality controls for both lazy orientations.

## In scope

- capacities zero through complete secondary view;
- LRU recency and deterministic tie-break;
- read fill, bypass, eviction, invalidation, and write allocation;
- exact capacity-dependent occupancy bounds;
- exhaustive bounded capacity verification.

## Out of scope

- Rust implementation;
- FIFO, random, LFU, adaptive, or learned replacement;
- automatic orientation or capacity choice;
- concurrency, atomicity, persistence, crash consistency;
- runtime, device, reduced-defect, or novelty claims.

## Exit gate

- capacity-zero behavior is complete;
- eviction and invalidation cannot be confused;
- write allocation obeys the same capacity;
- LRU/tie behavior is deterministic;
- no unresolved critical or major role finding.
