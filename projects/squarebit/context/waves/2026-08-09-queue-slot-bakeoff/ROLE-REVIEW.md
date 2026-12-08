# WP-SQ-010 Role Review

Date: 2026-08-09

Artifacts reviewed: `src/workloads.rs`, `tests/queue_slot.rs`, `RESULTS.md`,
and the WP-SQ-010 wave documents.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | The four states form one explicit cycle; each edge changes one coordinate and both implementations preserve the exact predecessor contract. |
| Information Theory Auditor | pass | Two state bits and one separately stored payload are counted without capacity inflation. |
| Computer Architecture Realist | finding closed | The first guarded lowering was correct but weaker than possible. Optimized guarded exchange collapses to the same one-CAS packed lowering, and the claimed distinction was withdrawn. |
| Experimental Methodologist | pass | Preregistered discriminators remain in the work package; their falsification and replacement lowering are recorded rather than rewritten. |
| Prior-Art & Novelty Auditor | defer | WP-SQ-002 still blocks novelty language for queue state machines, guarded atomics, and CAS lowering. |
| Reliability Steward | finding closed | A stopped owner can strand `WRITING` or `READING`; results now state that crash recovery, fairness, and reclamation are absent. |
| Algorithm Researcher | pass | The primitive is embedded in a payload-carrying producer/consumer lifecycle and compared with the strongest packed baseline. |
| ISA & Compiler Designer | pass | The guarded exchange lowering is explicit; guarded flip remains distinguished because it needs observed-target-dependent output. |
| Notation & Semantics Editor | pass | Display states, packed values, ownership meanings, and lifecycle order remain explicit. |
| Benchmark Numeracy Checker | pass | State observations, standalone loads, CAS attempts/failures, writes, no-op RMWs, and payload transfers are separate fields. |
| Research Integrity & Provenance | pass | The null result and discarded implementation are preserved; no physical inference is made. |
| Library Maintainer | pass | Both backends share one public algorithm and typed outcomes; invalid lifecycle edges return errors. |
| Fault & Security Boundary | defer | WP-SQ-003 owns stalled-owner denial of progress, fault injection, and contention leakage. |
| Research Panel | pass | The bakeoff successfully removed an apparent advantage by strengthening the control, which narrows the remaining physical hypothesis. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| SQQ-001 | major | Initial load-plus-CAS guarded lowering manufactured a mixed advantage/disadvantage against exact packed CAS. | Closed: fixed-value guarded exchange now uses one speculative strong CAS; the preregistered distinction is recorded as falsified. |
| SQQ-002 | major | Queue state costs omitted the payload read and write. | Closed: lifecycle cost now reports payload transfers separately. |
| SQQ-003 | major | Passing SPSC handoff could be misread as MPMC, fairness, or crash-recovery evidence. | Closed: those claims are explicitly excluded and stranded-owner states are documented. |

## Fixed point

WP-SQ-010 is admitted as a null logical result. There are no unresolved
critical or major findings. A physical guarded-axis advantage remains
hypothesized and requires WP-SQ-004 evidence; fault and novelty claims remain
deferred to WP-SQ-003 and WP-SQ-002.

## Validation record

```text
cargo fmt --check                                 pass
cargo clippy --all-targets --all-features         pass
cargo test --all-targets                          pass (28 integration tests)
check_roles.py .                                  pass
git diff --check                                  pass
```
