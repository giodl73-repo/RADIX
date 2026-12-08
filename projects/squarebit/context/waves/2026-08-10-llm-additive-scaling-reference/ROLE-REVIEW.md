# WP-SQ-060 Role Review

Date: 2026-08-10

Artifacts reviewed: `src/llm_tensor_fit.rs`,
`src/bin/llm_additive_scaling_report.rs`, `tests/llm_tensor_fit.rs`,
`src/llm_whole_model_quality.rs`, `tests/llm_whole_model_quality.rs`,
`specs/LLM-ADDITIVE-SCALING.md`, `docs/LLM-ADDITIVE-SCALING.md`, and this
reference wave.

## Disposition

| Role or lens | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | The midpoint-interval range is equivalent to symmetric threshold realizability; the four disjoint faces cover `a >= b >= 0`; every accepted solve reproduces its canonical half-open cuts. |
| Algorithm Researcher | pass | Production emits arrangement cells rather than filtering cubic triples, enforces a quadratic line-arrangement bound, retains linear temporary state, and shows 46.1132x measured speedup. |
| Experimental Methodologist | pass | Existing, exhaustive finite, 100,000 seeded random, transformation/adversarial, and all frozen K4 controls require per-group exact agreement; no aggregate tolerance can hide a failure. |
| Benchmark Numeracy Checker | pass | Both solvers use the same 6,144 groups, one thread, and one warm-up pass; latency distributions, throughput, weighted K5 projection, temporary bytes, and gate denominators are explicit. |
| Reliability Steward | pass | Nonfinite input, count/prefix/counter overflow, invalid cuts/endpoints, invariant failure, digest drift, oracle disagreement, and benchmark misuse fail closed; production has no fallback. |
| Library Maintainer | pass | Existing public production names retain semantics, explicit oracle names are diagnostic, instrumentation is additive, unrestricted DP has an owner oracle, and whole-model report schema is unchanged. |
| Research Integrity & Provenance | pass | The immutable SmolLM2 revision/digest and exact group selection are reproduced; generated reports remain ignored; the result is not promoted to model, kernel, or hardware quality. |
| Skeptical simplicity lens | pass | The implementation reuses prefix statistics and active-face solves, adds no heuristic optimizer or parallel rescue, and keeps the cubic path only as a clearly named oracle. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| LASR-001 | critical | Iterating all `(i,j,k)` triples and testing symmetry would disguise cubic work. | Closed: fixed `(i,k)` midpoint intersections produce a monotone contiguous `j` range; emitted cells are guarded by the quadratic line-arrangement bound. |
| LASR-002 | critical | Numerical pruning could remove the true optimum. | Closed: pruning starts from unconstrained segment SSE and subtracts a declared rounding allowance before comparison with a feasible incumbent. |
| LASR-003 | major | Equal values or coincident levels could produce unstable identities. | Closed: unique buckets are indivisible, threshold equality chooses the lower ordinal, and every coincident face emits its frozen canonical counts/boundaries. |
| LASR-004 | major | The scalable and oracle paths could share the same search bug. | Closed: the oracle retains cubic weak triples and all active faces; only compression, face algebra, and canonical result construction are shared. Broad finite, random, and frozen controls compare the complete output identity. |
| LASR-005 | major | A fast additive fitter would leave the unrestricted K5 control cubic. | Closed: the unrestricted owner is replaced by exact four-stage Bellman DP and checked against its explicit cubic oracle. |
| LASR-006 | major | Synthetic data could silently replace missing frozen custody. | Closed: real mode verifies the immutable digest and fails on absence/drift; `--synthetic` is a separate mode whose report is always held. |
| LASR-007 | major | Faster fitting could be reported as model or hardware evidence. | Closed: the claim boundary remains exact mathematical control only; K5 inference and K7/K8 claims remain separate gates. |
| LASR-008 | minor | Temporary-byte accounting could imply allocator-exact measurement. | Closed: the report labels the deterministic value as a conservative upper bound for retained compression/search payload, not process RSS. |
| LASR-009 | major | Raw-energy-scaled tolerances could mask wrong optima and reassignment disagreement after large common offsets. | Closed after scoped Codex review: all optimization/error arithmetic is centered on a finite range midpoint, public levels are rebased only after selection, and tie/invariant tolerances use translation-invariant centered residual scale. A `1e12` offset regression and continuous fuzz comparisons pass. |
| LASR-010 | minor | The wave was described as admitted before its repository validation record was closed. | Closed after scoped Codex review: admission language is retained only with all required validation gates recorded below. |
| LASR-011 | major | Whole-model execution independently rounded four fitted levels even though serialization charged only rounded midpoint and offset metadata, allowing one-ULP assignment and reconstruction drift. | Closed after scoped Codex review: metadata is rounded first and the executable codebook is derived from those three stored `f32` values using `f32` arithmetic. Ordering gates and reported control SSEs now use executable rounded codebooks, while ideal fitter agreement remains separate evidence. A deterministic one-ULP regression requires exact metadata-to-level and assignment identity. |

## Fixed point

WP-SQ-060 is admitted. There are no unresolved critical or major findings.
The exact scalable solver owns production and whole-model fitting; the cubic
oracle remains diagnostic only.

## Validation record

```text
cargo fmt --check                                 pass
cargo clippy --all-targets --all-features         pass
cargo test --all-targets                          pass (263 tests)
check_roles.py .                                  pass
git diff --check                                  pass
release frozen K4 benchmark                       pass (6,144/6,144; 46.1132x; 11.2690 min)
scoped Codex review                               pass (P1 metadata execution, offset arithmetic, and gate sequencing fixed)
```
