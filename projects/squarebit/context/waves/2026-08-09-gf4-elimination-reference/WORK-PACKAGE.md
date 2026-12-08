# WP-SQ-019: GF(4) elimination reference

## Objective

Implement WP-SQ-018's canonical RREF algorithm and three arithmetic backends,
then exhaustively verify agreement and structural invariants over the complete
2-by-3 matrix domain.

## In scope

- typed `Gf4`, packed LUT, and explicit X/Y coefficient backends;
- deterministic RREF, rank, pivot columns, and structural validator;
- input-dependent field, primitive, table, branch, and movement trace;
- packed input validation before lookup access;
- exhaustive 4,096-input backend agreement and idempotence tests.

## Out of scope

- linear-system consistency, solutions, null space, determinant, or inverse;
- packed-newtype API implementation or mutation testing;
- human defect-rate, wall-clock, SIMD, cache, circuit, or device experiments;
- performance, reliability, or novelty claims.

## Exit gate

- every 2-by-3 input agrees across all backends;
- every output satisfies canonical RREF and typed RREF is idempotent;
- control-flow and abstract field counts agree across backends;
- raw packed invalid states fail before table access;
- strict Rust, repository, and role gates pass.
