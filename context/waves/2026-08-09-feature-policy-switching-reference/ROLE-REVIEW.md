# WP-SQ-048 Role Review

Date: 2026-08-09

Artifacts reviewed: `src/feature_switching.rs`,
`tests/feature_switching.rs`, `specs/FEATURE-POLICY-SWITCHING.md`, and the
WP-SQ-048 wave documents.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | Overhead is assessed after feature replay and never changes semantic outputs. |
| Information Theory Auditor | pass | Transition charges do not alter information capacity. |
| Computer Architecture Realist | pass | Classification and three key components are explicit; coefficients remain unsourced abstract loss. |
| Device Physics Reviewer | defer | No physical mechanism, migration model, or measured coefficient exists. |
| Experimental Methodologist | pass | Exact zero, break-even, classification, order reversal, multi-component, fallback, unknown-key, and overflow controls discriminate the model. |
| Prior-Art & Novelty Auditor | pass | Transition sensitivity is conventional with no novelty claim. |
| Reliability Steward | pass | Decision keys are checked against the candidate matrix and all arithmetic fails closed. |
| Algorithm Researcher | pass | The break-even surface distinguishes logical routing benefit from deployable advantage. |
| ISA & Compiler Designer | defer | No instruction, conversion, cache migration, or actual classifier sequence is modeled. |
| Notation & Semantics Editor | pass | Logical loss, four charges, transition flags/counts, adjusted loss, and comparison are distinct. |
| Citation & Evidence Editor | pass | Better/tie/worse results remain simulated under declared coefficients. |
| Benchmark Numeracy Checker | pass | Static 6, feature 0, one capacity change, one/two orientation changes, and exact 5/6/7 sensitivity agree. |
| Research Integrity & Provenance | pass | Ordered test decisions and coefficient assumptions remain in the returned assessment. |
| Fault & Security Boundary | defer | Concurrent switching, adversarial schedules, leakage, crash, and recovery remain outside scope. |
| Library Maintainer | pass | The additive pure assessment consumes immutable holdout output and validates consistency. |
| Research Panel | pass | The order-dependent win/loss reversal blocks promotion of zero-cost feature results to architecture advantage. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| FPSR-001 | major | The assessment could accept fabricated keys outside the candidate matrix. | Closed: every decision key must occur in the embedded static candidate rows. |
| FPSR-002 | major | Aggregate feature loss could disagree with decision losses. | Closed: checked per-decision sum must equal the feature aggregate before transitions. |
| FPSR-003 | major | Initial capacity adjustment could disappear behind orientation focus. | Closed: row/plane/plane fixture reports one capacity change independently of one orientation change. |
| FPSR-004 | major | Break-even might be approximate or weighted implicitly. | Closed: costs 5, 6, and 7 yield exact better/tie/worse magnitudes under zero other coefficients. |
| FPSR-005 | major | Logical record-order invariance might be incorrectly retained for deployment. | Closed: reordered fixture changes one orientation transition to two and flips the disposition at cost 4. |
| FPSR-006 | major | Fallback might look harmless because it does not switch. | Closed: positive classification cost makes equal-logical-loss fallback strictly worse than static. |
| FPSR-007 | minor | One boundary changing several components might receive one charge. | Closed: a valid matrix key fixture changes and charges all three components independently. |

## Fixed point

WP-SQ-048 is admitted. There are no unresolved critical or major findings.
The reference establishes an exact abstract break-even surface and shows that
deployment ordering can reverse the feature selector's disposition. A later
wave requires sourced architecture coefficients or must model migration and
state-conversion work before any runtime/hardware claim. Optimal scheduling,
physical performance, concurrency, persistence, security, reduced-defect, and
novelty claims remain held.

## Validation record

```text
cargo fmt --check                                 pass
cargo clippy --all-targets --all-features         pass
cargo test --all-targets                          pass (165 integration tests)
check_roles.py .                                  pass
git diff --check                                  pass
```
