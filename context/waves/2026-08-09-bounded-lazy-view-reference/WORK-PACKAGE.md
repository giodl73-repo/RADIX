# WP-SQ-036: bounded lazy view reference

## Objective

Implement deterministic LRU capacities for both lazy orientations and verify
semantic agreement, occupancy bounds, and phase behavior.

## In scope

- capacity zero through complete secondary view;
- LRU hit refresh and deterministic eviction;
- read bypass/fill and opposite write update/allocation;
- semantic invalidation distinct from capacity eviction;
- exact initial, peak, and final representation bits;
- exhaustive two-by-two operation pairs for every capacity.

## Out of scope

- other replacement or automatic selection policies;
- real workload distributions and warm-start probabilities;
- concurrency, atomicity, persistence, or crash consistency;
- runtime, generated instructions, device, reduced-defect, or novelty claims.

## Exit gate

- every capacity/policy matches eager observations and final state;
- capacity-zero retains no secondary state;
- LRU reuse and thrashing fixtures have exact event counts;
- eviction, invalidation, and bypass remain distinct;
- occupancy never exceeds capacity;
- strict Rust, repository, and role gates pass.
