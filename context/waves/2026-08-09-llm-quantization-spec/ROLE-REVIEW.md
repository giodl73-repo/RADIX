# WP-SQ-049 Role Review

Date: 2026-08-09

Artifacts reviewed: `docs/LLM-APPLICATIONS.md`,
`specs/LLM-QUANTIZATION.md`, and this wave record.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | The parallelogram identity exactly separates additive two-axis codebooks from codebooks requiring interaction. |
| Information Theory Auditor | pass | One Squarebit is consistently two bits/four states and is compared with packed INT2 and two binary cells. |
| Computer Architecture Realist | pass | Lookup, axis tests, interaction, multiplication, accumulation, movement, and metadata are not declared free. |
| Device Physics Reviewer | defer | No independently sensed two-axis cell, circuit, or measured coefficient is supplied. |
| Experimental Methodologist | pass | LUT, packed INT2, nonseparable, interaction, overflow, and K/V capacity controls can remove the proposed advantage. |
| Prior-Art & Novelty Auditor | pass | QLoRA, AQLM, QuIP#, BitNet, MatMul-free models, and KIVI are identified as prior art; no novelty claim is made. |
| Reliability Steward | pass | Checked widened reconstruction and accumulation plus typed incompatibility are required. |
| Algorithm Researcher | pass | The wave targets matrix-vector decode, the dominant reusable primitive, while holding end-to-end claims. |
| ISA & Compiler Designer | defer | No instruction sequence, vector width, packing ABI, or target kernel exists before WP-SQ-050. |
| Notation & Semantics Editor | pass | Four-state, two-bit, 4-bit, index, codebook, axis, and interaction have separate meanings. |
| Citation & Evidence Editor | pass | Nearby primary papers support only existing LLM quantization practices; Squarebit relevance remains hypothesized. |
| Benchmark Numeracy Checker | pass | Capacity denominators and unweighted trace fields are explicit; physical units are prohibited. |
| Research Integrity & Provenance | pass | Real-model results are withheld until tensors, model identity, tokenizer, corpus, and evaluation procedure are versioned. |
| Fault & Security Boundary | defer | Malformed external tensors, adversarial indices, side channels, and concurrent runtime state remain later work. |
| Library Maintainer | pass | The proposed API can remain additive and typed without changing established Squarebit algebra. |
| Research Panel | pass | The specification identifies a plausible LLM application while preserving decisive conventional baselines and negative results. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| LLMQ-001 | critical | “Four-bit” could falsely assign four information bits to four states. | Closed: one Squarebit is defined as a 2-bit/four-state index; 4-bit quantization requires 16 states. |
| LLMQ-002 | major | Merely storing INT2 could be presented as an LLM advantage. | Closed: packed INT2 is capacity-matched and must produce identical decoded arithmetic. |
| LLMQ-003 | major | Independent axes may not represent a learned four-entry codebook. | Closed: the parallelogram test rejects nonseparable codebooks; LUT and interaction remain controls. |
| LLMQ-004 | major | K and V could be incorrectly packed together because both are called two-bit. | Closed: independent two-bit K and V indices require four bits and 16 joint states. |
| LLMQ-005 | major | Operation counts could be promoted to speed or energy. | Closed: traces are unweighted and all runtime, physical, and quality claims remain held. |
| LLMQ-006 | major | Quantization prior art could be reframed as Squarebit novelty. | Closed: primary sources establish the surrounding 2/4-bit, codebook, ternary, and KV-cache work. |
| LLMQ-007 | minor | Arbitrary codebook order could silently inherit INT2 ordinal meaning. | Closed: ordering is semantic and must be explicit in every codebook. |

## Fixed point

WP-SQ-049 is admitted. There are no unresolved critical or major findings.
WP-SQ-050 may implement the checked codebook decompositions, matrix-vector
lowerings, and unweighted traces in Rust. Model quality, real tensor fitting,
optimized runtime, physical performance, security, reduced-error, and novelty
claims remain held.
