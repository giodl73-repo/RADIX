# WP-SQ-028 Role Review

Date: 2026-08-09

Artifacts reviewed: `src/state_matrix.rs`, `tests/state_matrix.rs`,
`specs/STATE-MATRICES.md`, `docs/MULTIDIMENSIONAL-STATE.md`, and the WP-SQ-028
wave documents.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | Product state, constraints, local transition, directed relation, and schedule are distinct typed objects; arithmetic matrix multiplication is absent. |
| Information Theory Auditor | pass | Capacity is exactly `I * D` bits after checked construction; allowed-state constraints can only reduce admitted states. |
| Computer Architecture Realist | pass | Row/scalar/plane agreement establishes semantics only; independently optimized packed-row, bitset/SIMD, and sparse controls remain WP-SQ-029. |
| Device Physics Reviewer | defer | The Rust row representation establishes no physical cell, sensing, writing, routing, or row/plane access advantage. |
| Experimental Methodologist | pass | Exhaustive view round trips, exhaustive small local states, explicit failure fixtures, and an intentional schedule-divergence witness discriminate the semantics. |
| Prior-Art & Novelty Auditor | defer | WP-SQ-027 bounds transition-system and symbolic-state prior art; no novelty promotion occurs here. |
| Reliability Steward | pass | Invalid rule effects, constraints, addresses, and schedules are rejected; failures preserve state and candidates remain observable. |
| Algorithm Researcher | pass | Selection, plane reduction, directed propagation, and schedules are sufficient for bounded graph and workflow fixtures next. |
| ISA & Compiler Designer | pass | Rule validation, local transition, snapshot round, plane projection, and relation propagation have separate API contracts. |
| Notation & Semantics Editor | pass | `[item][dimension]`, `[dimension][item]`, and `[source][destination]` are explicitly named at every conversion boundary. |
| Benchmark Numeracy Checker | pass | Dense relation edges, mask operations, reads, writes, snapshots, constraints, and schedule steps are separately counted without physical weights. |
| Research Integrity & Provenance | pass | The artifact is labeled implemented software semantics, not novel mathematics or measured hardware. |
| Fault & Security Boundary | pass | Schedules are fully validated before mutation and arbitrary external callbacks cannot alter deterministic constraint behavior. |
| Library Maintainer | pass | The module is dependency-free, safe Rust with typed errors, canonical constraints, const-generic shapes, and no changes to existing interpretation APIs. |
| Research Panel | pass | The bounded reference is ready for state workloads while numeric, complex, GF(4), spatial, and tagged investigations remain co-equal. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| SMR-001 | major | Arbitrary constraint callbacks could make a supposedly deterministic trace depend on external mutable state. | Closed: callbacks were replaced by inspectable `StateConstraint` values, supplied per item. |
| SMR-002 | major | Discovering an invalid in-place schedule after earlier writes could leave a partial update. | Closed: the entire permutation is validated before the first mutation, with preservation tests. |
| SMR-003 | major | Overlapping set, clear, and toggle effects would make rule order semantically significant. | Closed: pairwise overlap is rejected during typed rule construction. |
| SMR-004 | major | Converting among row, scalar, and plane views could be mistaken for an optimized-lowering performance comparison. | Closed: the result is labeled semantic equivalence; independent engines are assigned to WP-SQ-029. |
| SMR-005 | major | Iteration order could be mistaken for an implementation detail. | Closed: immutable snapshot and explicit in-place propagation have a retained divergence witness. |
| SMR-006 | minor | Capacity reporting could silently saturate on an overflowing shape. | Closed: construction checks `I * D`; public capacity remains exact while trace conversion saturation is explicit. |
| SMR-007 | minor | Relation direction could be inferred inconsistently. | Closed: storage and tests use `[source][destination]`, and all dense edges are counted. |

## Fixed point

WP-SQ-028 is admitted. There are no unresolved critical or major findings.
WP-SQ-029 may specify independent packed-row, bitset/SIMD, scalar, and sparse
control engines plus graph and workflow bakeoffs; WP-SQ-030 may implement the
reviewed design. General model checking,
concurrency, device realization, physical performance, reduced-defect, and
novelty claims remain held.

## Validation record

```text
cargo fmt --check                                 pass
cargo clippy --all-targets --all-features         pass
cargo test --all-targets                          pass (91 integration tests)
check_roles.py .                                  pass
git diff --check                                  pass
```
