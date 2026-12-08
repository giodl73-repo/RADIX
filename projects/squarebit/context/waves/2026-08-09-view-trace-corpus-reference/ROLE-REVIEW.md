# WP-SQ-040 Role Review

Date: 2026-08-09

Artifacts reviewed: `src/view_corpus.rs`, `src/view_workloads.rs`,
`tests/view_corpus.rs`, `specs/VIEW-TRACE-CORPUS.md`, and the WP-SQ-040 wave
documents.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | Arbitrary replay remains eager-equivalent; aggregation and dominance operate only on event vectors. |
| Information Theory Auditor | pass | Representation metrics remain distinct from canonical information and no capacity gain is claimed. |
| Computer Architecture Realist | pass | Caller-declared abstract metrics are not interpreted as time, energy, instructions, or hardware-cache behavior. |
| Device Physics Reviewer | defer | No physical weighting, circuit, metadata storage, sensing, or device data is supplied. |
| Experimental Methodologist | pass | Direction reversal, equal ties, record-order invariance, exact doubling, eager controls, and pressure tradeoffs are discriminating fixtures. |
| Prior-Art & Novelty Auditor | pass | Typed corpora and Pareto analysis remain conventional methods with no novelty claim. |
| Reliability Steward | pass | Constructors fail closed, analysis validates objectives before replay, and semantic divergence aborts all output. |
| Algorithm Researcher | pass | Conditional frontiers preserve real tradeoffs and make later selector assumptions inspectable. |
| ISA & Compiler Designer | defer | Abstract replay does not establish lowering, instructions, or target behavior. |
| Notation & Semantics Editor | pass | Corpus, record, origin, metric, direction, candidate, dominance, and frontier have separate typed meanings. |
| Citation & Evidence Editor | pass | Captured/transcribed labels explicitly carry no authenticity or representativeness promotion. |
| Benchmark Numeracy Checker | pass | Trace count, total operations, ordered objectives, exact totals, and candidate keys are retained. |
| Research Integrity & Provenance | pass | Schema, IDs, origin, source locator, initial state, and complete program maintain custody within the in-memory boundary. |
| Fault & Security Boundary | defer | Untrusted serialization, digest verification, resource limits, timing leakage, and adversarial ingestion remain outside scope. |
| Library Maintainer | pass | The arbitrary-program function is additive and the workload runner delegates to it exactly. |
| Research Panel | pass | The reference provides evidence-preserving narrowing without crossing into unsourced recommendation. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| VTCR-001 | major | Public fields could allow invalid corpus records after construction. | Closed: record/corpus custody fields are private with validating constructors and read-only accessors. |
| VTCR-002 | major | Objective validation after replay could waste work or expose partial results. | Closed: nonempty/unique objectives are checked before the first trace replay. |
| VTCR-003 | major | Aggregation could hide a semantic mismatch. | Closed: every candidate key, final state, and observation sequence is checked against eager output before addition. |
| VTCR-004 | major | A frontier might silently encode minimization for every metric. | Closed: exact direction-reversal tests move the frontier as declared. |
| VTCR-005 | major | Candidate equality could be broken by key tie-breaking. | Closed: strict improvement is required; the plane-scan control retains all eight equal plane-primary candidates. |
| VTCR-006 | major | Record ordering could change checked totals or frontier order. | Closed: reversed two-record corpora produce identical candidate totals and frontier. |
| VTCR-007 | minor | Generated and arbitrary replay paths could drift. | Closed: the workload runner delegates to arbitrary replay and exact equality is tested. |

## Fixed point

WP-SQ-040 is admitted. There are no unresolved critical or major findings.
The implementation establishes conditional multiobjective analysis only. A
later wave may freeze a safe serialization format and resource limits, or may
specify train/test-separated prediction with explicit loss. Authenticity,
representativeness, recommendation, automatic selection, runtime, hardware,
physical, atomicity, crash, security, reduced-defect, and novelty claims remain
held.

## Validation record

```text
cargo fmt --check                                 pass
cargo clippy --all-targets --all-features         pass
cargo test --all-targets                          pass (136 integration tests)
check_roles.py .                                  pass
git diff --check                                  pass
```
