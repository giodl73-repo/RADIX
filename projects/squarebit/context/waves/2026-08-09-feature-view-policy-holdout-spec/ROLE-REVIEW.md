# WP-SQ-045 Role Review

Date: 2026-08-09

Artifacts reviewed: `specs/FEATURE-VIEW-POLICY-HOLDOUT.md`,
`specs/STATIC-VIEW-POLICY-HOLDOUT.md`, and this wave record.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | Feature extraction reads operation kinds only and cannot alter canonical state semantics. |
| Information Theory Auditor | pass | Three policy classes add no logical state capacity. |
| Computer Architecture Realist | pass | Switching and classifier overhead remain excluded and therefore cannot support hardware-performance claims. |
| Device Physics Reviewer | defer | No device corpus, physical weights, or switching circuitry exists. |
| Experimental Methodologist | pass | Static baseline, class/per-trace oracles, mixed improvement, unseen fallback failure, and order invariance discriminate the hypothesis. |
| Prior-Art & Novelty Auditor | pass | Categorical routing and empirical-risk class models are conventional controls. |
| Reliability Steward | pass | Existing loss/leakage gates execute first; unseen classes fail over deterministically rather than guessing. |
| Algorithm Researcher | pass | The feature directly represents the row/plane dimensional-access hypothesis without using outcome leakage. |
| ISA & Compiler Designer | defer | Operation class is abstract and switching/lowering costs remain absent. |
| Notation & Semantics Editor | pass | Observed model, global fallback, deployed key, class oracle, and per-trace oracle remain distinct. |
| Citation & Evidence Editor | pass | Synthetic success and failure remain simulated, not predictive external evidence. |
| Benchmark Numeracy Checker | pass | Raw operation counts, class trace counts, all losses, denominators, and regret inequalities are explicit. |
| Research Integrity & Provenance | pass | The exact same split custody is reused and record order cannot alter the result. |
| Fault & Security Boundary | defer | Poisoning, adversarial feature manipulation, confidentiality, and timing remain outside scope. |
| Library Maintainer | pass | Static validation/loss helpers can be reused internally without widening public mutation. |
| Research Panel | pass | The required unseen-class failure prevents a simple routing win from becoming a universal selector claim. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| FVPH-001 | major | Feature extraction might inspect candidate costs or test outcomes. | Closed: it uses only operation variant counts before replay. |
| FVPH-002 | major | Missing training classes might silently borrow a favorable test policy. | Closed: they use the global static training key and are explicitly marked fallback. |
| FVPH-003 | major | A per-trace oracle could be mistaken for deployable selection. | Closed: oracle fields are evaluation-only and the deployed decision is separately retained. |
| FVPH-004 | major | Feature success could omit classifier/switching overhead. | Closed: overhead absence is explicit and blocks runtime/hardware promotion. |
| FVPH-005 | major | Success on observed classes could hide failure to extrapolate. | Closed: an unseen-class shift must reproduce static regret through fallback. |
| FVPH-006 | major | Record ordering could change first-minimizer class models. | Closed: candidate order is fixed; aggregation is record-order invariant and tested. |
| FVPH-007 | minor | Balanced reads/writes could be assigned inconsistently. | Closed: equality maps exactly to `Balanced`, independent of operation subtype. |

## Fixed point

WP-SQ-045 is admitted. There are no unresolved critical or major findings.
WP-SQ-046 may implement the three-class feature selector, explicit fallback,
static baseline, class/per-trace oracles, mixed improvement, and unseen-class
failure. Optimality, statistical generalization, online switching, sourced
weights, runtime, hardware, physical, security, reduced-defect, and novelty
claims remain held.
