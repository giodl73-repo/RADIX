# WP-SQ-014 Role Review

Date: 2026-08-09

Artifacts reviewed: `specs/GF4.md`, `docs/GF4-MATRICES.md`, the amended
algorithm roadmap, and this wave record.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | The irreducible polynomial, basis, multiplication reduction, identities, inverses, and matrix product are explicit. |
| Information Theory Auditor | pass | One field symbol is exactly one two-bit Squarebit; matrices add no hidden capacity. |
| Computer Architecture Realist | pass | A field operation, native instruction, cell transition, and matrix datapath are not assumed equivalent. |
| Device Physics Reviewer | defer | WP-SQ-004 owns whether cross-axis products or reductions have a useful physical realization. |
| Experimental Methodologist | pass | Exhaustive scalar laws and packed, polynomial, bit-sliced, table/SIMD, and layout controls are preregistered. |
| Prior-Art & Novelty Auditor | pass | GF(4), finite-field matrices, coding theory, and linear network coding are labeled established; only architectural fit remains a research question. |
| Reliability Steward | defer | Symbol errors, erasures, correlated axis faults, decoding, and correction overhead require a later coding/reliability wave. |
| Algorithm Researcher | pass | Matrix/vector, elimination, coding, and network-coding workloads exercise cross-axis field products and aggregate topology. |
| ISA & Compiler Designer | pass | `Gf4` is a distinct type; conversions and lowerings are explicit and measurable. |
| Notation & Semantics Editor | pass | `(x,y)` display, packed order, polynomial coefficients, and spatial row/column indices are distinguished. |
| Benchmark Numeracy Checker | pass | Field-level counts and lowered Boolean, lookup, transfer, layout, and depth counts remain separate. |
| Research Integrity & Provenance | pass | Primary historical sources are named and the wave disclaims origin and performance claims. |
| Fault & Security Boundary | defer | Data-dependent lookup timing and fault propagation belong to implementation and reliability review. |
| Library Maintainer | pass | The spec calls for a separate field type and dimension-safe const-generic matrix API. |
| Research Panel | pass | GF(4) matrices are a coherent, falsifiable algebraic branch that preserves the project's state/topology/algebra separation. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| GFS-001 | major | XOR addition alone could make ordinary `B^2` look like GF(4). | Closed: field multiplication and inversion exist only on the `Gf4` type. |
| GFS-002 | major | Packed bit order and `(x,y)` display order could reverse alpha and one. | Closed: the complete four-value mapping is normative. |
| GFS-003 | major | A 2D matrix drawing could be promoted as a physical array or routing win. | Closed: topology and device realization are explicitly independent. |
| GFS-004 | major | Established finite-field and coding work could be presented as Squarebit novelty. | Closed: scope, sources, and claim boundary label those foundations established. |
| GFS-005 | minor | A field-operation count could hide lookup or Boolean lowering cost. | Closed: the required cost vector records both abstraction levels and conversions. |

## Fixed point

WP-SQ-014 is admitted. There are no unresolved critical or major findings.
Rust implementation is held for WP-SQ-015. Device, performance, reliability,
and coding-system claims remain deferred.
