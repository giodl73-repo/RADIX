# WP-SQ-016: GF(4) lowering specification

## Objective

Define exact equivalent scalar and matrix lowerings and an unweighted trace
vector for the first GF(4) implementation bakeoff.

## In scope

- direct polynomial, three-product, and packed LUT16 multiplication;
- coefficient versus packed addition counts;
- binary fan-in critical-path convention;
- naive rectangular matrix traffic and accumulation counts;
- exhaustive correctness controls and interpretation boundary.

## Out of scope

- Rust implementation;
- wall-clock benchmarking, compiler code generation, SIMD, cache, or routing;
- device weights, native instructions, or physical realization;
- Gaussian elimination and coding workloads;
- advantage or novelty claims.

## Exit gate

- all lowerings are algebraically equivalent to the admitted field product;
- unlike primitive events remain separate;
- matrix formulas match the specified loop and accumulator convention;
- Pareto and incomparability language prevents unsupported ranking;
- no unresolved critical or major role finding.
