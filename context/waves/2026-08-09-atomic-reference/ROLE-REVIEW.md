# WP-SQ-009 Role Review

Date: 2026-08-09

Artifacts reviewed: `src/atomic.rs`, `tests/atomic.rs`, `README.md`, and the
WP-SQ-009 wave documents.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | Full CAS and guarded X/Y exchange and flip preserve the four-state domain; the complete sequential `XCHG.X.IF.Y` table is tested. |
| Information Theory Auditor | pass | Packing four states into `AtomicU8` is reported as two logical bits, with no capacity claim. |
| Computer Architecture Realist | pass | The type explicitly identifies ordinary packed `AtomicU8` and CAS loops as the baseline, not native Squarebit hardware. |
| Experimental Methodologist | pass | Sequential tables, invalid orders, publication, contention, and forbidden torn observations have deterministic test contracts. The stress test is not presented as a formal proof. |
| Prior-Art & Novelty Auditor | defer | WP-SQ-002 owns CAS, guarded atomics, multiword CAS, and state-machine prior art before novelty language. |
| Reliability Steward | pass | Coherent mismatch states, failed attempts, retries, carry-over guard checks, and forbidden states remain observable. |
| Algorithm Researcher | defer | A later bakeoff must embed the primitive in queue-slot, lifecycle, or metadata workloads rather than benchmark CAS in isolation. |
| ISA & Compiler Designer | pass | Success/failure ordering pairs are validated; lowering to load plus weak CAS loop is explicit. |
| Notation & Semantics Editor | pass | Geometric `SWAP` remains distinct from guarded `XCHG.X.IF.Y`; X/Y guards and targets are explicit. |
| Benchmark Numeracy Checker | pass | Observations, attempts, and failures are returned separately; no synthetic time or energy score is reported. |
| Research Integrity & Provenance | pass | Implemented packed behavior is separated from ideal architecture and measured device claims. |
| Library Maintainer | pass | Invalid ordering returns typed errors; public values cannot escape the four-state invariant; the crate remains dependency-free and unsafe-free. |
| Fault & Security Boundary | defer | WP-SQ-003 owns fault injection, contention leakage, denial-of-progress, and side-channel analysis. |
| Research Panel | pass | The reference establishes a fair conventional CAS baseline and preserves the claim boundary required for a future native comparison. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| SQA-001 | major | An `AtomicSquarebit` name could imply special hardware. | Closed: type and wave documentation identify the implementation as packed `AtomicU8`; no native claim is admitted. |
| SQA-002 | major | Rust atomics panic for some invalid ordering combinations. | Closed: load, store, and compare-exchange orderings are validated and return typed errors before reaching the standard atomic. |
| SQA-003 | minor | Full-CAS mismatch originally returned its state but not the cost of the failed attempt. | Closed: mismatch now reports one observation, attempt, and failure, matching the cost-vector policy. |
| SQA-004 | minor | A finite stress run could be mistaken for proof of linearizability. | Closed: the wave labels it a forbidden-state stress case; arbitrary-history model checking remains out of scope. |

## Fixed point

WP-SQ-009 is admitted. There are no unresolved critical or major findings.
Prior-art, workload, physical, and assurance claims remain deferred to their
named future packages.

## Validation record

```text
cargo fmt --check                                 pass
cargo clippy --all-targets --all-features         pass
cargo test --all-targets                          pass (22 integration tests)
check_roles.py .                                  pass
git diff --check                                  pass
```
