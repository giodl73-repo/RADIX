# WP-SQ-018: GF(4) elimination specification

## Objective

Define a canonical RREF experiment across typed field, packed lookup, and
explicit X/Y coefficient backends and state what it can establish about logic
clarity and bug resistance.

## In scope

- deterministic pivot, normalization, elimination, rank, and pivot semantics;
- three exact storage/arithmetic backends;
- symbolic operation and movement trace;
- RREF laws, backend agreement, and exhaustive 2x3 scope;
- invalid packed input and “less buggy” evidence boundaries.

## Out of scope

- Rust implementation;
- linear-system solution classification or null-space basis;
- human defect-rate experiment or mutation campaign;
- wall-clock, SIMD, cache, device, or reliability measurements;
- performance or novelty claims.

## Exit gate

- RREF and backend behavior are fully deterministic;
- inverse is used only on nonzero pivots;
- strong packed typing is acknowledged as a safety control;
- invariants and exhaustive domain are testable;
- no unresolved critical or major role finding.
