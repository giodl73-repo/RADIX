# WP-SQ-046 Role Review

Date: 2026-08-09

Artifacts reviewed: `src/feature_policy.rs`, `src/static_policy.rs`,
`tests/feature_policy.rs`, `specs/FEATURE-VIEW-POLICY-HOLDOUT.md`, and the
WP-SQ-046 wave documents.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | Operation-kind classification and policy routing leave eager-controlled state semantics unchanged. |
| Information Theory Auditor | pass | Class routing changes materialization policy, not information capacity. |
| Computer Architecture Realist | pass | Classifier and switching overhead remain unmodeled and block runtime/hardware promotion. |
| Device Physics Reviewer | defer | No device evidence, sourced weights, or switching circuit exists. |
| Experimental Methodologist | pass | Feature invariance, mixed improvement, unseen fallback failure, oracle inequalities, and record-order controls discriminate interpolation from extrapolation. |
| Prior-Art & Novelty Auditor | pass | Categorical routing is conventional and carries no novelty claim. |
| Reliability Steward | pass | Static loss/leakage gates remain first and missing classes follow deterministic fallback. |
| Algorithm Researcher | pass | The feature eliminates observed row/plane mixture regret while retaining unseen-class failure. |
| ISA & Compiler Designer | defer | Abstract operation classes do not establish compiler lowering or switch cost. |
| Notation & Semantics Editor | pass | Features, classes, trained models, fallback, decisions, and two oracle levels are distinct. |
| Citation & Evidence Editor | pass | Both improvement and failure remain simulated synthetic results under miss loss. |
| Benchmark Numeracy Checker | pass | Static loss 6, feature loss 0, unseen regret 9, class counts, and oracle inequalities agree. |
| Research Integrity & Provenance | pass | Original split custody is reused; feature extraction ignores metadata and candidate outcomes. |
| Fault & Security Boundary | defer | Poisoning, feature manipulation, confidentiality, timing, and model extraction remain outside scope. |
| Library Maintainer | pass | Shared validation/loss helpers are crate-private and public APIs remain additive and immutable. |
| Research Panel | pass | The observed/unseen contrast supports a narrow workload-conditioned result without universal selection claims. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| FVPR-001 | major | Classifier might accidentally depend on state values or addresses. | Closed: paired programs with different values/addresses but identical operation kinds produce identical features. |
| FVPR-002 | major | Feature result might omit the static comparator. | Closed: the complete `StaticPolicyHoldout` is embedded in every feature result. |
| FVPR-003 | major | A favorable missing-class key could leak from the test oracle. | Closed: missing classes copy the global static training key and carry an explicit fallback flag. |
| FVPR-004 | major | Selected loss could appear better than an oracle due to arithmetic or alignment error. | Closed: checked sums/subtractions and exact key lookup enforce selected >= class oracle >= per-trace oracle. |
| FVPR-005 | major | Mixed-class improvement could be described as extrapolation. | Closed: observed-class fixture improves 6 to 0; unseen-class fixture remains at regret 9 and is documented separately. |
| FVPR-006 | major | Reordering records might alter class models or aggregate regret. | Closed: reversed training/test orders preserve models, static candidate totals, class oracles, and regrets. |
| FVPR-007 | minor | Empty balanced training class might look like a learned model. | Closed: it reports zero training traces, no class loss, and `global_static_fallback = true`. |

## Fixed point

WP-SQ-046 is admitted. There are no unresolved critical or major findings.
The reference establishes that a pre-outcome dimensional-access class can
repair mixture shift across observed classes but cannot extrapolate to unseen
classes. A later wave may model policy-switching overhead or compare richer
predeclared features. Optimality, statistical generalization,
representativeness, online adaptation, sourced weights, runtime, hardware,
physical, security, reduced-defect, and novelty claims remain held.

## Validation record

```text
cargo fmt --check                                 pass
cargo clippy --all-targets --all-features         pass
cargo test --all-targets                          pass (158 integration tests)
check_roles.py .                                  pass
git diff --check                                  pass
```
