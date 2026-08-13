# WP-SQ-017 Role Review

Date: 2026-08-09

Artifacts reviewed: `src/gf4_trace.rs`, `tests/gf4_lowering.rs`,
`specs/GF4-LOWERING.md`, README and roadmap updates, and this wave record.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | All 16 scalar operand pairs and all 65,536 pairs of 2-by-2 matrices agree with the independent admitted field/matrix oracle. |
| Information Theory Auditor | pass | Symbol capacity is unchanged and the packed LUT footprint remains exactly 32 static bits. |
| Computer Architecture Realist | pass | The trace preserves the AND/XOR Pareto trade and leaves lookup latency incomparable rather than inventing a common cycle cost. |
| Device Physics Reviewer | defer | Physical weights and realization of coefficient products, reductions, memory, and wiring remain WP-SQ-004 work. |
| Experimental Methodologist | pass | Exhaustive equivalence and exact rectangular count fixtures cover semantics and instrumentation separately. |
| Prior-Art & Novelty Auditor | pass | The implementation makes no originality claim for finite-field multiplication or its factorization. |
| Reliability Steward | defer | Fault injection for coefficient gates and lookup contents remains a later wave. |
| Algorithm Researcher | pass | Matrix traces compose the scalar kernel while preserving workload dimensions and output equality. |
| ISA & Compiler Designer | defer | These traces do not stand in for generated instructions, vector shuffles, or accelerator datapaths. |
| Notation & Semantics Editor | pass | Lowering names and distinct coefficient, packed, field, table, and depth columns match the specification. |
| Benchmark Numeracy Checker | pass | A 2x3 by 3x2 fixture produces 12 multiplies, 8 additions, 24 input loads, and 4 stores; each lowering then matches its derived primitive counts. |
| Research Integrity & Provenance | pass | The admitted result is a trade, not a win; lookup incomparability and all null physical conclusions remain visible. |
| Fault & Security Boundary | defer | A concrete indexed-table implementation requires timing and address-leakage review. |
| Library Maintainer | pass | The trace composes existing validated types, uses no unsafe code, and does not weaken matrix invariants. |
| Research Panel | pass | The reference converts the matrix intuition into a reproducible first bakeoff without crossing its evidence boundary. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| GFI-001 | major | Operation counters could disagree with the executed lowering formula. | Closed: scalar exact-count fixtures accompany exhaustive result agreement. |
| GFI-002 | major | Table footprint could be charged once per multiplication and inflate the control. | Closed: trace merging retains the maximum static 32-bit footprint. |
| GFI-003 | major | Matrix code could add every product to zero and overcharge accumulation. | Closed: the first product initializes each output; exact fixture observes `C-1` additions. |
| GFI-004 | major | Exhaustive scalar tests might miss matrix indexing faults. | Closed: every pair in the complete 256-state 2-by-2 matrix space is tested across all lowerings. |
| GFI-005 | minor | Compact algebraic names triggered strict readability lint. | Closed: implementation names each coefficient and intermediate while the specification retains concise equations. |

## Fixed point

WP-SQ-017 is admitted. There are no unresolved critical or major findings.
The result is a Pareto trade between coefficient formulas and an incomparable
lookup control. Performance, device, ISA, security, reliability, elimination,
and coding claims remain held.

## Validation record

```text
cargo fmt --check                                 pass
cargo clippy --all-targets --all-features         pass
cargo test --all-targets                          pass (61 integration tests)
check_roles.py .                                  pass
git diff --check                                  pass
```
