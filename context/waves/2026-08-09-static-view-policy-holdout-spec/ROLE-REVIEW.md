# WP-SQ-043 Role Review

Date: 2026-08-09

Artifacts reviewed: `specs/STATIC-VIEW-POLICY-HOLDOUT.md`,
`specs/VIEW-TRACE-CORPUS.md`, and this wave record.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | Selection consumes only eager-equivalent candidate event vectors and does not alter state semantics. |
| Information Theory Auditor | pass | Weighted loss does not change logical capacity or representation accounting. |
| Computer Architecture Realist | pass | Abstract event weights remain declared assumptions and are not called time, energy, or hardware cost. |
| Device Physics Reviewer | defer | No sourced physical weights or measured device corpus exists. |
| Experimental Methodologist | pass | Disjoint holdout, complete ties, fixed-policy oracle, matched control, and mandatory distribution-shift failure form a discriminating baseline. |
| Prior-Art & Novelty Auditor | pass | Empirical-risk selection and holdout regret are conventional methods with no novelty claim. |
| Reliability Steward | pass | Loss, leakage, key alignment, and checked arithmetic fail before a partial evaluation is returned. |
| Algorithm Researcher | pass | A static selector establishes the generalization floor before adding features or adaptation. |
| ISA & Compiler Designer | defer | Weighted model events do not establish instruction lowering or target performance. |
| Notation & Semantics Editor | pass | Training minimizer, selected key, test minimizer, fixed oracle, and regret remain distinct. |
| Citation & Evidence Editor | pass | Synthetic holdout results retain simulated status and weights retain assumption custody. |
| Benchmark Numeracy Checker | pass | Positive weights, summed-event denominator, trace/operation counts, losses, and regret are explicit. |
| Research Integrity & Provenance | pass | Corpus/trace/source overlap checks are retained without inflating them into proof of independence. |
| Fault & Security Boundary | defer | Adversarial model extraction, poisoning, confidential traces, and timing remain outside scope. |
| Library Maintainer | pass | The selector can reuse public corpus analysis and remain an isolated additive module. |
| Research Panel | pass | The required negative shift result prevents premature automatic-policy promotion. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| SVPH-001 | major | Training/test records could be identical under different corpus containers. | Closed: corpus IDs, trace IDs, and source locators must be cross-split disjoint. |
| SVPH-002 | major | Zero or duplicate terms could disguise undeclared loss dimensions. | Closed: terms are nonempty, unique by metric, and strictly positive. |
| SVPH-003 | major | Minimizing cache hits would reverse their ordinary interpretation. | Closed: `CacheHits` is rejected until an explicit reward-to-loss transform exists. |
| SVPH-004 | major | Saturation could change selected keys or regret. | Closed: metric-weight products, sums, and regret arithmetic use checked `u128`. |
| SVPH-005 | major | One deterministic tie-break could hide policy ambiguity. | Closed: every training and test minimizer is reported; first-key selection is labeled as tie control only. |
| SVPH-006 | major | A per-trace oracle could exaggerate regret. | Closed: oracle is one fixed key over the complete test corpus. |
| SVPH-007 | major | A matched fixture alone could imply generalization. | Closed: a row/plane distribution-shift fixture with required positive regret is retained. |
| SVPH-008 | minor | Longer traces could be silently normalized away. | Closed: raw event sums are canonical and both operation denominators are reported. |

## Fixed point

WP-SQ-043 is admitted. There are no unresolved critical or major findings.
WP-SQ-044 may implement the static holdout selector, exact loss rows, complete
ties, leakage rejection, matched control, and retained distribution-shift
failure. Sourced weights, statistical independence, representativeness,
features, adaptation, cross-validation, runtime, hardware, physical, security,
reduced-defect, and novelty claims remain held.
