# WP-SQ-014: GF(4) matrix specification

## Objective

Define an explicit four-element-field interpretation for Squarebits and matrix
algebra over SquareGrid topology without conflating storage, topology, algebra,
or physical implementation.

## In scope

- polynomial basis and coordinate mapping;
- scalar addition, multiplication, inversion, and division semantics;
- exhaustive field-law requirements;
- matrix shapes and multiplication;
- exact conversions between typed field matrices and SquareGrid;
- controls, cost vector, workloads, and primary prior art.

## Out of scope

- Rust implementation;
- Gaussian elimination and coding implementation;
- claims of novel field mathematics;
- physical cell, native instruction, routing, density, or performance claims.

## Exit gate

- one field representation and display convention are unambiguous;
- `B^2`, `GF(4)`, `Z4`, and complex modes remain separate;
- field and matrix laws have exhaustive or deterministic test requirements;
- packed, polynomial, bit-sliced, and accelerator controls are mandatory;
- no unresolved critical or major role finding.
