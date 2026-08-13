# WP-SQ-023: tagged quantity specification

## Objective

Define a Squareword mode whose X lane is a number and Y lane is an immutable
descriptor key for quantity, unit, numeric encoding, source, and policy.

## In scope

- cell, word, and partitioned tag-mode distinction;
- seven-dimensional SI compatibility plus quantity kind;
- exact scale/affine conversion and rounding/overflow behavior;
- source and derived-provenance policies;
- registry identity/version integrity;
- whole-word atomicity boundary and conventional controls;
- bounded initial Rust scope.

## Out of scope

- Rust implementation;
- complete SI or non-SI unit registry;
- uncertainty propagation or metrological traceability;
- general dynamic descriptor allocation;
- physical, performance, reliability, or defect-rate claims.

## Exit gate

- tag granularity and descriptor semantics are explicit;
- compatibility cannot be inferred from unit ID alone;
- affine point and interval rules are distinct;
- source policy does not masquerade as conversion;
- registry and atomicity dependencies are visible;
- no unresolved critical or major role finding.
