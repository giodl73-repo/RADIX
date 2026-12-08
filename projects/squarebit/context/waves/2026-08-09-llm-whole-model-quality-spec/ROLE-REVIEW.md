# WP-SQ-057 Role Review

Date: 2026-08-09

Artifacts reviewed: `specs/LLM-WHOLE-MODEL-QUALITY.md`,
`docs/LLM-QUALITY-SOURCE.md`, and the WP-SQ-057 wave record.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | Unrestricted, additive, affine, and higher-bit codebooks retain distinct constraints and typed identities. |
| Information Theory Auditor | pass | Capacity matching counts two index bits per four-state weight and exposes every metadata bit. |
| Computer Architecture Realist | pass | Quality eligibility is separated from kernels, movement, and physical sensing. |
| Device Physics Reviewer | defer | No cell, circuit, read, write, or cross-talk behavior is tested. |
| Experimental Methodologist | pass | Model, tokenizer, corpus, tensors, groups, token positions, controls, and decision rule are frozen before outcomes. |
| Prior-Art & Novelty Auditor | pass | GPTQ, AWQ, WikiText, Llama, and low-bit quantization remain prior art; no novelty claim is made. |
| Reliability Steward | pass | Digests, bounds, repeated-run controls, typed failures, and exact denominator checks fail closed. |
| Algorithm Researcher | pass | The experiment can falsify the scalar additive path rather than merely demonstrate execution. |
| ISA & Compiler Designer | defer | No packed ABI, instruction, vector lowering, or executable kernel is selected. |
| Notation & Semantics Editor | pass | Weight SSE, target NLL, perplexity, divergence, agreement, and storage are never conflated. |
| Citation & Evidence Editor | pass | Immutable upstream identities, digests, licenses, and method precedents are recorded. |
| Benchmark Numeracy Checker | pass | Token weighting, raw-sum aggregation, metadata denominators, and nondominance comparisons are explicit. |
| Research Integrity & Provenance | pass | The owner-first path avoids replacing the working model with a favorable custom implementation. |
| Fault & Security Boundary | pass | Offline digest verification precedes bounded parsing; no untrusted network retrieval occurs during evaluation. |
| Library Maintainer | pass | One Candle owner path and existing fitters avoid a parallel Transformer or quantizer implementation. |
| Research Panel | pass | The slice is narrow enough to run and strong enough to stop the LLM scalar track if controls dominate it. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| LMQS-001 | critical | A custom Transformer path could make favorable quality differences uninterpretable. | Closed: pinned Candle Llama remains the owner for BF16 and every reconstructed variant. |
| LMQS-002 | major | Dataset-loader or tokenizer drift could change scored tokens. | Closed: exact files, revisions, byte counts, digests, row joining, tokenization, blocking, and denominator are frozen. |
| LMQS-003 | major | Activation-aware tuning could leak evaluation outcomes into the first baseline. | Closed: calibration, protected channels, exceptions, and activation weighting are excluded and reserved for K6. |
| LMQS-004 | major | A favorable scalar score could hide a quality/storage trade-off. | Closed: raw metrics and serialized bits use a strict Pareto rule with no automatic weighted winner. |
| LMQS-005 | major | Quantizing tied embeddings or norms could confound projection-matrix evidence. | Closed: only the named 210 projection matrices are quantized; embeddings, output projection, and norms remain BF16. |
| LMQS-006 | major | Sliding windows or selective exclusions could double-count or improve the sample. | Closed: nonoverlapping 2,048-token blocks, fixed target shifts, dropped tail reporting, and identical positions are mandatory. |
| LMQS-007 | major | Two-bit indices could be compared while omitting codebook metadata. | Closed: per-group metadata and all retained BF16 tensors are counted by format. |
| LMQS-008 | minor | One small English model and WikiText-2 may not generalize. | Closed as a claim boundary; broader models, corpora, tasks, and generation remain future evidence. |

## Internal and external comparison

| Analogue | Classification | Use |
|---|---|---|
| Prior Squarebit tensor fitters | reuse | Exact grouping, deterministic ties, source custody, and additive proof invariants |
| Squarebit policy Pareto analysis | adapt | Nondominance across quality and storage instead of unsourced weights |
| Squarebit grouped-dot result | reuse | Packed-bitplane control and explicit null-result posture |
| GPTQ WikiText-2 evaluation | adapt | Raw rows joined with double line feeds and 2,048-token blocks |
| AWQ activation-aware quantization | avoid in V1 | Calibration changes the question and belongs to K6 |
| Candle Llama model | reuse | Working Rust owner system for all forward passes |

## Fixed point

WP-SQ-057 is admitted for implementation as WP-SQ-058. There are no unresolved
critical or major findings. A favorable quality result can authorize only a
separate kernel specification; a dominated additive result stops that promotion
for the frozen model/corpus pair.
