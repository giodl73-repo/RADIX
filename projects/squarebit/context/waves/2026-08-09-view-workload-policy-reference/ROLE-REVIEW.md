# WP-SQ-038 Role Review

Date: 2026-08-09

Artifacts reviewed: `src/bounded_view.rs`, `src/view_workloads.rs`,
`tests/bounded_view.rs`, `tests/view_workloads.rs`,
`specs/VIEW-WORKLOAD-POLICIES.md`, and the WP-SQ-038 wave documents.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | All candidate traces preserve eager observations and final Boolean-product state. |
| Information Theory Auditor | pass | Policy metadata and redundant slices do not alter `ID` information bits; representation bits remain explicit. |
| Computer Architecture Realist | pass | LRU/FIFO timestamps are abstract policy state, not claimed as free hardware or target-cache behavior. |
| Device Physics Reviewer | defer | Physical tag, timestamp, comparator, port, routing, area, energy, and device costs remain unmodeled. |
| Experimental Methodologist | pass | Exact divergence, capacity-zero tie, scan affinity, invalidation, phase, and complete-capacity controls discriminate the variables. |
| Prior-Art & Novelty Auditor | pass | LRU, FIFO, working sets, and scans remain conventional controls without novelty promotion. |
| Reliability Steward | pass | Both policies retain per-operation consistency/occupancy verification and fail closed on invalid parameters. |
| Algorithm Researcher | pass | The full candidate matrix exposes conditional tradeoffs without manufacturing a universal policy. |
| ISA & Compiler Designer | defer | The event vector does not establish generated instructions, lowering, or a target cache implementation. |
| Notation & Semantics Editor | pass | Orientation, replacement, capacity, invalidation, eviction, refresh, and bypass remain separately typed/accounted. |
| Benchmark Numeracy Checker | pass | Candidate count is exactly `2(D+1)+2(I+1)` and every row retains the complete unweighted vector. |
| Research Integrity & Provenance | pass | Synthetic cold starts, exact fixtures, null controls, and unsupported external relevance remain visible. |
| Fault & Security Boundary | defer | Timing leakage, adversarial schedules, races, crashes, and recovery remain outside scope. |
| Library Maintainer | pass | Explicit replacement is additive; the original function delegates exactly to LRU and existing tests remain valid. |
| Research Panel | pass | The implementation supports later sourced selection research while correctly withholding a selector today. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| VWPR-001 | major | Adding a policy field could silently change legacy bounded behavior. | Closed: the legacy function delegates to explicit LRU and is tested across both orientations and every capacity. |
| VWPR-002 | major | FIFO hits or cached writes might refresh insertion order. | Closed: exact read-hit and cached-write pressure fixtures distinguish FIFO from LRU. |
| VWPR-003 | major | The bakeoff could emit semantically incomparable candidates. | Closed: all seven families and every candidate are checked against eager observations and final state. |
| VWPR-004 | major | A result field could imply an unsourced winner. | Closed: output contains candidates and full traces only; no score, rank, Pareto flag, or selected policy exists. |
| VWPR-005 | major | Workload generation could divide by zero or partially emit invalid programs. | Closed: cycles, item/dimension shape, and hot-set size are prevalidated before generation. |
| VWPR-006 | major | FIFO/LRU duplicates might be discarded. | Closed: capacity-zero exact ties remain emitted and tested as null controls. |
| VWPR-007 | minor | Candidate count could be misreported for rectangular matrices. | Closed: a 3-by-2 fixture asserts all 14 candidates from `2(D+1)+2(I+1)`. |

## Fixed point

WP-SQ-038 is admitted. There are no unresolved critical or major findings.
The reference establishes conditional policy behavior only. A later wave may
ingest declared external traces or define a cross-validated selector, but must
freeze weights/loss and train/test separation first. Runtime, instruction,
hardware, atomicity, crash, physical, reduced-defect, security, and novelty
claims remain held.

## Validation record

```text
cargo fmt --check                                 pass
cargo clippy --all-targets --all-features         pass
cargo test --all-targets                          pass (128 integration tests)
check_roles.py .                                  pass
git diff --check                                  pass
```
