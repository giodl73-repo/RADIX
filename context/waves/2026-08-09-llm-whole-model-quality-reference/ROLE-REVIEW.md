# WP-SQ-058 Role Review

Date: 2026-08-09

Artifacts reviewed: `src/llm_whole_model_quality.rs`,
`src/bin/llm_whole_model_quality.rs`, `tests/llm_whole_model_quality.rs`,
`Cargo.toml`, `Cargo.lock`, `CONTEXT.md`, `README.md`, `AGENTS.md`, and the
WP-SQ-058 reference wave record and
`docs/LLM-WHOLE-MODEL-QUALITY-RESULT.md`.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | Owner, affine, unrestricted, additive, and INT4 sanity variants remain distinct typed identities with explicit admissibility rules. |
| Information Theory Auditor | pass | Capacity matching keeps two index bits on the comparable variants and charges every metadata bit plus retained BF16 tensors. |
| Computer Architecture Realist | pass | The implementation reports only quality/storage evidence and keeps runtime or hardware promotion out of scope. |
| Device Physics Reviewer | defer | No device, sensing, write, endurance, or cross-talk evidence is added. |
| Experimental Methodologist | pass | The accepted report retains all 148 complete blocks and 302,956 paired positions with no outcome-dependent exclusion; all artifact digests and report gates pass. |
| Prior-Art & Novelty Auditor | pass | Candle, WikiText-2, GPTQ-style blocking, and low-bit quantization remain prior art with no new novelty claim. |
| Reliability Steward | pass | Digests, lengths, shapes, token IDs, metric bounds, report acceptance, and malformed-input failures all fail closed. |
| Algorithm Researcher | pass | The vertical slice can now falsify or preserve additive eligibility on the frozen corpus without introducing a second Transformer implementation. |
| ISA & Compiler Designer | defer | No executable kernel, ABI, vector lowering, or deployment format is claimed. |
| Notation & Semantics Editor | pass | BF16 owner reproduction, target NLL, perplexity, Jensen-Shannon divergence, agreement, and serialized bits remain separate quantities. |
| Citation & Evidence Editor | pass | Source custody, pinned crate versions, and the held-result boundary are explicit. |
| Benchmark Numeracy Checker | pass | Token denominators, per-group metadata, and nondominance comparisons are exact and unweighted. |
| Research Integrity & Provenance | pass | The evaluator stays offline and records held status instead of fabricating a result. |
| Fault & Security Boundary | pass | Digest verification precedes parsing, and diagnostic reports cannot be mis-labeled as accepted evidence. |
| Library Maintainer | pass | Existing fitters are reused, Candle remains the owner path, and the new adapter stays within the repository’s Rust-only rule. |
| Research Panel | pass | Additive remains nondominated at both group sizes and advances only to a separately specified kernel bakeoff; severe absolute two-bit quality loss remains a named negative result. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| LMQR-001 | major | No accepted full-corpus result has been retained yet. | Closed: the accepted report covers 148 complete blocks and 302,956 paired target positions; the retained result document records every aggregate quality and storage outcome. |
| LMQR-002 | minor | CPU-only whole-model evaluation may take substantially longer than the earlier tensor-fit waves. | Closed as a workflow boundary: bounded diagnostic mode is explicit, typed, and cannot produce an accepted report. |
| LMQR-003 | critical | The first specification did not state that Candle CPU matrix multiplication cannot execute BF16, leaving the `F32` `VarBuilder` upcast open to misinterpretation. | Closed before result admission: the specification now requires BF16-rounded weight values followed by the same exact `f32` CPU upcast for owner and candidate tensors; native BF16 execution is not claimed. |
| LMQR-004 | major | The first owner-repeat gate compared two maps cloned from one in-memory safetensors load rather than two independent artifact loads. | Closed before result admission: the repeat side rereads, rehashes, reparses, and rebuilds the pinned model artifact before comparison. |
| LMQR-005 | major | The first real-model diagnostic compared `f32`-rounded additive levels with the fitter's `f64` optimum using an `f64`-epsilon tolerance and rejected a 9.44e-9 conversion difference. | Closed before inference: the fitter proof remains exact, while the adapter comparison now uses the declared bounded `f32` conversion tolerance. |
| LMQR-006 | critical | Direct K4 fitting does not scale to the frozen whole model: 4,976,640 groups require 101,183,385,600 weak-partition evaluations before inference. | Closed by WP-SQ-060: the exact scalable solver passes 6,144/6,144 frozen oracle comparisons, a 46.1132x single-thread speedup, and an 11.2690-minute projected K5 fit with no fallback. |
| LMQR-007 | major | Nondominance could be misreported as preservation of BF16 model quality even though every two-bit variant has severe absolute degradation. | Closed: the result leads with the distinction between Pareto eligibility and deployable quality, reports additive perplexity at 10.81x and 15.47x the owner, and retains K6 calibration and K7 runtime as separate experiments. |
| LMQR-008 | major | A lower additive reconstruction SSE could be treated as sufficient model evidence without paired inference metrics. | Closed: the decision uses mean NLL, JS divergence, exact top-token agreement, and total serialized bits over identical positions; reconstruction SSE remains diagnostic only. |

## Fixed point

WP-SQ-058 is **admitted** for frozen K5 quality-and-storage evidence. Additive
is eligible for a separately specified K7 kernel bakeoff because it remains
nondominated at both group sizes. This is not a claim of acceptable two-bit
model quality, runtime speedup, or hardware advantage.

## Validation record

```text
cargo fmt --check                                 pass
cargo clippy --all-targets --all-features        pass
cargo test --all-targets                          pass
check_roles.py .                                  pass
git diff --check                                  pass
accepted full-corpus evaluation                   pass (148 blocks; 302,956 positions)
```
