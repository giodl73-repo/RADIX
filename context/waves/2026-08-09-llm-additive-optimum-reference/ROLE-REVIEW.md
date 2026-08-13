# WP-SQ-056 Role Review

Date: 2026-08-09

Artifacts reviewed: `src/llm_tensor_fit.rs`,
`src/bin/llm_tensor_fit.rs`, `tests/llm_tensor_fit.rs`,
`specs/LLM-ADDITIVE-OPTIMUM.md`, and
`docs/LLM-ADDITIVE-OPTIMUM-RESULT.md`.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | Weak-boundary enumeration covers unused levels and every additive-cone face; nearest reassignment is an enforced proof invariant. |
| Information Theory Auditor | pass | Four symbols and distinct reconstruction levels are not conflated; coincident faces remain explicit. |
| Computer Architecture Realist | defer | No runtime or data-movement conclusion follows from reconstruction fitness. |
| Device Physics Reviewer | defer | No device claim is tested. |
| Experimental Methodologist | pass | The exact prior source and all 6,144 value-independent groups are paired. |
| Prior-Art & Novelty Auditor | pass | No constrained-quantization novelty claim is made. |
| Reliability Steward | pass | Finite arithmetic, digest, ingestion, error ordering, and reassignment fail closed. |
| Algorithm Researcher | pass | The solver is globally exhaustive for ordered scalar nearest assignments and recovers 30.77% of the projection penalty. |
| ISA & Compiler Designer | defer | No ABI, lowering, vector kernel, or instruction claim is introduced. |
| Notation & Semantics Editor | pass | All four error notions and both penalty denominators remain named separately. |
| Citation & Evidence Editor | pass | Immutable model provenance and raw-report custody are reproduced. |
| Benchmark Numeracy Checker | pass | Raw sums reproduce the 0.61377-point penalty and all paired breakdowns. |
| Research Integrity & Provenance | pass | The failed first run and proof correction are recorded before result admission. |
| Fault & Security Boundary | pass | Untrusted-format controls remain bounded to declared tensors and verified bytes. |
| Library Maintainer | pass | The pure public fitter is adapter-independent, deterministic, typed, and tested. |
| Research Panel | pass | The result is favorable but bounded: joint fitting helps, while a measurable additive cost remains. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| LAOR-001 | critical | Nonempty assignment clusters omit valid constrained optima. | Closed before acceptance: weak boundaries include empty clusters; the original real-data run failed its reassignment invariant and no result was retained. |
| LAOR-002 | major | A numerical local solution could slip outside the additive cone. | Closed: all disjoint active sets are solved and feasibility-filtered. |
| LAOR-003 | major | Optimization gains could be overstated as eliminating additive cost. | Closed: the remaining 0.61377-point penalty is primary alongside 30.77% recovery. |
| LAOR-004 | major | Projection and global-fit samples could differ. | Closed: every source, tensor, group size, ordinal, and count is inherited unchanged. |
| LAOR-005 | major | Weight reconstruction could imply LLM or hardware quality. | Closed: perplexity, tasks, kernels, and devices remain explicitly held. |
| LAOR-006 | minor | Unused-level support could suggest selected degeneracy. | Closed: all 6,144 selected solutions are strict interior; face counts are reported. |

## Fixed point

WP-SQ-056 is admitted. There are no unresolved critical or major findings. The
globally optimal additive codebook is a substantially stronger control than
projection, but whole-model quality remains the next required evidence layer.

## Validation record

```text
cargo fmt --check                                 pass
cargo clippy --all-targets --all-features         pass
cargo test --all-targets                          pass (189 integration + 1 library + 3 adapter tests)
check_roles.py .                                  pass
git diff --check                                  pass
```
