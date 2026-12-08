# WP-SQ-031: dual-view state coherence specification

## Objective

Define the storage and update tradeoff between one authoritative orientation
and an eagerly maintained row-plus-plane view.

## In scope

- row-only, plane-only, and eager-dual policies;
- typed row/plane reads and replacements;
- full-program prevalidation;
- storage, access, extraction, and counterpart-update counts;
- bounded exhaustive equivalence and coherence plan.

## Out of scope

- Rust implementation;
- lazy caches, dirty state, eviction, or adaptive policy;
- concurrency, atomicity, distributed coherence, or persistence;
- runtime, generated instructions, device, reduced-defect, or novelty claims.

## Exit gate

- stored capacity and excluded work are explicit;
- every policy has exact operation semantics;
- invalid input cannot partially execute;
- eager coherence is an after-every-operation invariant;
- no unresolved critical or major role finding.
