# WP-SQ-020: GF(4) four-of-two erasure specification

## Objective

Specify an exhaustively testable linear erasure workload that encodes two field
symbols into four and recovers from any two correct survivors.

## In scope

- fixed systematic generator and encoding equations;
- deterministic augmented-matrix recovery through three admitted backends;
- survivor consistency checks and typed failures;
- capacity, erasure guarantee, and exhaustive test domain;
- semantic-simplicity and prior-art claim boundaries.

## Out of scope

- Rust implementation;
- unknown-error correction or probabilistic channels;
- general Reed-Solomon parameters, polynomial decoding, or larger fields;
- physical reliability, performance, mutation, or human defect studies;
- novelty claims.

## Exit gate

- all six generator row pairs are rank two;
- recovery and failure behavior are deterministic;
- extra survivor handling cannot hide inconsistency;
- code rate and information capacity are explicit;
- no unresolved critical or major role finding.
