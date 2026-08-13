# WP-SQ-027: multidimensional state matrix specification

## Objective

Define state across items, local Boolean dimensions, relationships, and time
without silently importing numeric matrix algebra or hardware atomicity.

## In scope

- `S[item, dimension]` semantics;
- product state plus workload constraints;
- guarded local transitions and named failure outcomes;
- snapshot versus in-place scheduling;
- item relations and explicit Boolean-semiring propagation;
- row-packed, plane-packed, scalar, sparse, and Dimbit controls;
- bounded next Rust scope.

## Out of scope

- Rust implementation;
- arbitrary temporal logic or general model checker;
- dynamic sparse topology engine;
- distributed transactions;
- physical, performance, reliability, defect-rate, or novelty claims.

## Exit gate

- every axis has one declared meaning;
- matrix shape does not imply arithmetic multiplication;
- row and whole-matrix atomicity cannot be confused;
- update scheduling is observable and explicit;
- strongest ordinary binary controls are mandatory;
- no unresolved critical or major role finding.
