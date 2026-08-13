# WP-SQ-017: GF(4) lowering trace reference

## Objective

Implement WP-SQ-016's three exact GF(4) lowerings and verify their scalar,
matrix, operation-count, traffic, storage, and depth contracts.

## In scope

- direct coefficient, three-product, and packed LUT16 scalar traces;
- unweighted field, coefficient, packed, lookup, traffic, storage, and depth
  counters;
- rectangular matrix multiplication trace with first-product initialization;
- exhaustive scalar and 2-by-2 matrix equivalence tests;
- deterministic rectangular cost fixtures.

## Out of scope

- elapsed-time benchmark, optimized compiler code, SIMD, cache, or routing;
- weighted score or physical device model;
- Gaussian elimination, coding, and reliability workloads;
- native-operation, novelty, or performance claims.

## Exit gate

- every scalar pair and every pair of 2-by-2 matrices agrees across models;
- exact scalar and rectangular matrix counts match the frozen specification;
- lookup storage is static rather than multiplied by invocation count;
- lookup latency remains outside binary-gate depth;
- strict Rust, repository, and role gates pass.
