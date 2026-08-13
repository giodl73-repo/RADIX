# WP-SQ-030: state lowering bakeoff reference

## Objective

Implement four independent storage paths for the frozen graph and workflow
kernels and verify exact agreement over complete bounded input spaces.

## In scope

- private packed-row, bit-plane, scalar-cell, and sparse-plane stores;
- public lowering selection, trace, cost, and typed-error APIs;
- dense graph frontier/visited/blocked round;
- selected workflow present/claimed/complete/failed claim;
- bounded exhaustive oracles and access-tradeoff fixtures.

## Out of scope

- timing benchmarks, generated instruction inspection, or physical weights;
- packed, SIMD, or sparse adjacency representations;
- multiword bit planes beyond 128 items;
- concurrency, transactions, atomicity, or fault injection;
- device, reduced-defect, capacity, or novelty claims.

## Exit gate

- every lowering has an independent kernel path;
- bounded outputs and advanced counts match transparent oracles;
- dense relation work is identical across graph paths;
- unrelated storage-event fields remain zero;
- row- and plane-oriented retained fixtures expose different access vectors;
- strict Rust, repository, and role gates pass.
