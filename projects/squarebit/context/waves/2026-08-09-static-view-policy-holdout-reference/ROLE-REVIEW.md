# WP-SQ-044 Role Review

Date: 2026-08-09

Artifacts reviewed: `src/static_policy.rs`, `tests/static_policy.rs`,
`specs/STATIC-VIEW-POLICY-HOLDOUT.md`, and the WP-SQ-044 wave documents.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | Selection reads eager-controlled cost vectors and never alters state or observation semantics. |
| Information Theory Auditor | pass | Loss and regret do not change state capacity or representation-bit accounting. |
| Computer Architecture Realist | pass | Integer event weights are explicit assumptions, not physical or target-machine costs. |
| Device Physics Reviewer | defer | No device corpus or sourced latency, energy, area, error, or endurance weights exist. |
| Experimental Methodologist | pass | Matched, bidirectional shift, overlap, tie, order, and overflow controls expose both success and failure. |
| Prior-Art & Novelty Auditor | pass | Static empirical-risk selection and holdout regret remain conventional controls. |
| Reliability Steward | pass | Loss/split validation precedes replay and every weighted arithmetic path is checked. |
| Algorithm Researcher | pass | Exact shift regret establishes the static-policy floor and motivates only a later feature baseline. |
| ISA & Compiler Designer | defer | Selected abstract layout does not establish lowering or generated performance. |
| Notation & Semantics Editor | pass | Training minima, deployed tie-break, test minima, selected test loss, and regret are separately reported. |
| Citation & Evidence Editor | pass | Matched/shifted fixtures are labeled simulated under synthetic corpora and declared weights. |
| Benchmark Numeracy Checker | pass | All 16 candidates, eight-way scan ties, nine operations, loss terms, and regret denominators agree. |
| Research Integrity & Provenance | pass | Direct identity/source overlap fails while the limit of string-disjointness remains stated. |
| Fault & Security Boundary | defer | Poisoning, confidentiality, model extraction, and adversarial scheduling remain outside scope. |
| Library Maintainer | pass | The additive module reuses corpus analysis and exports a complete immutable result. |
| Research Panel | pass | The positive shift-regret nullifies any claim that one learned static layout universally generalizes. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| SVPR-001 | major | Selection might return only one key and hide eight-way scan ties. | Closed: all training/test minimizers are returned; the first is separately named as deterministic deployment. |
| SVPR-002 | major | Train/test candidate order could silently diverge. | Closed: candidate count and every paired key must align before loss rows are accepted. |
| SVPR-003 | major | Weight multiplication could overflow before aggregation. | Closed: each product and accumulated sum uses checked `u128`; an exact overflow control fails the evaluation. |
| SVPR-004 | major | A matched zero-regret case could be promoted as robust prediction. | Closed: bidirectional row/plane shifts each retain exact regret 9 as mandatory negative results. |
| SVPR-005 | major | Reward-like cache hits could enter minimized loss backwards. | Closed: `CacheHits` fails with an explicit transform-required error. |
| SVPR-006 | major | Source overlap could survive distinct corpus and trace IDs. | Closed: exact source-locator overlap is independently rejected. |
| SVPR-007 | minor | Loss-term ordering could alter the scalar result. | Closed: reversed metric/weight term order preserves every candidate loss and selection result. |

## Fixed point

WP-SQ-044 is admitted. There are no unresolved critical or major findings.
The reference establishes that a static policy can fit a matched synthetic
distribution and fail exactly under row/plane shift. A later wave may compare
a predeclared feature-based selector against this static baseline, retaining
the same split, loss, oracle, and regret controls. Sourced weights,
representativeness, statistical independence, online adaptation, runtime,
hardware, physical, security, reduced-defect, and novelty claims remain held.

## Validation record

```text
cargo fmt --check                                 pass
cargo clippy --all-targets --all-features         pass
cargo test --all-targets                          pass (152 integration tests)
check_roles.py .                                  pass
git diff --check                                  pass
```
