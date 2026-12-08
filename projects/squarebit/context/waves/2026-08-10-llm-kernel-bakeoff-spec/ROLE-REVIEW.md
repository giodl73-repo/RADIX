# WP-SQ-067 Role Review

Date: 2026-08-10

Artifacts reviewed: `specs/LLM-KERNEL-BAKEOFF.md`,
`specs/LLM-GROUPED-DOT.md`, `docs/LLM-WHOLE-MODEL-QUALITY-RESULT.md`, and this
wave record.

## Disposition

| Role or lens | Result | Finding or rationale |
|---|---|---|
| ISA & Compiler Designer | pass | V1 names x86-64 AVX2, requires an optimized safe SIMD/library seam, records feature detection, and forbids scalar bit-at-a-time promotion. |
| Computer Architecture Realist | pass | Packing, cache state, metadata, activation/output movement, temporary storage, preparation, latency, and throughput are charged separately. |
| Experimental Methodologist | pass | Actual and balanced indices, randomized order, 30 samples, noise guards, cold/warm lanes, and second-process reproduction can falsify a nominal win. |
| Benchmark Numeracy Checker | pass | Medians, tails, MAD, exact denominators, bytes, and break-even reuse replace minimum-only timing and unsourced cycle claims. |
| Reliability Steward | pass | Malformed blocks, invalid ordinals, unsupported SIMD, nonfinite values, overflow, and output mismatch fail before retained timing. |
| Library Maintainer | pass | The scalar grouped-dot owner remains authoritative; optimized kernels are a new bounded module and do not change K5 quantization semantics. |
| Research Integrity & Provenance | pass | Severe K5 quality loss stays adjacent to runtime evidence, and CPU results cannot promote ISA, device, or end-to-end claims. |
| Skeptical simplicity lens | pass | The axis and packed-bitplane lanes are required semantic aliases; if they differ without a declared implementation cause, the benchmark is rejected rather than celebrated. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| LKB-001 | critical | Comparing additive factoring with per-weight scalar INT2 decode would manufacture a speedup. | Closed: `PACKED-BITPLANE-ADD` receives the identical three-sum lowering and optimized lane. |
| LKB-002 | critical | Naming two conventional bitplanes X/Y could be mistaken for new hardware behavior. | Closed: `AXIS-ADD` and `PACKED-BITPLANE-ADD` are mandatory storage/arithmetic aliases; a difference is a benchmark defect unless explicitly implementation-owned. |
| LKB-003 | major | Prepacking or materialization could be free in one lane and charged in another. | Closed: one-shot charges every conversion; repeated-use reports preparation and reuse break-even separately. |
| LKB-004 | major | Minimum wall time could hide noise, thermal drift, or ordering bias. | Closed: retained distributions, MAD-based noise guards, deterministic randomized order, cache lanes, and second-process reproduction are required. |
| LKB-005 | major | Synthetic balanced indices could hide real cache and ordinal-density behavior. | Closed: actual frozen K5 indices are primary, with balanced data retained only as a control. |
| LKB-006 | major | A microkernel win could be promoted despite unusable model quality. | Closed: the 10.81x/15.47x additive perplexity ratios remain mandatory context and K7 stays separate from model acceptance. |
| LKB-007 | major | Unsafe intrinsics could bypass repository policy. | Closed: V1 requires a safe SIMD or established library seam and retains the crate's `unsafe_code = forbid` policy. |
| LKB-008 | minor | Hardware counters could be inferred from wall-clock throughput. | Closed: V1 reports wall time and exact logical bytes only; counters require a separately verified lane. |
| LKB-009 | critical | K5 has no deployable checkpoint, so implementations could choose different prepacked inputs and move conversion work outside one-shot timing. | Closed after scoped Codex review: `SQK1` freezes a 100-byte file header, nine tagged and framed records in one exact order, row-major two-bit packing, representation-specific metadata, exact activation generation, provenance, and trailing digest. Generation is separately measured, both processes consume byte-identical artifacts, and every runtime-specific transform is charged. |
| LKB-010 | major | The combined MAD noise guard was not computable and could change dominance outcomes. | Closed after scoped Codex review: the guard is exactly `max(1%, MAD_A/median_A + MAD_B/median_B)`, metric-direction inequalities are explicit, byte counts remain exact, and process disagreement is inconclusive. |
| LKB-011 | critical | The first SQK1 draft did not frame multiple tensors and representations, so independent writers could not produce identical files. | Closed after the second scoped Codex review: fixed-width field offsets, tags, record counts, record order, dimensions, payload lengths, metadata ordering, balanced ordinals, activation seeds, and digest coverage are all normative. |
| LKB-012 | major | Activation generation subtracted `2^23` before defining a signed type, permitting unsigned underflow. | Closed after the third scoped Codex review: the top 24 bits are converted to mathematical `i64` before subtraction and exact `f32` scaling. |
| LKB-013 | major | Memory dominance alternated between a combined byte objective and separate payload/scratch objectives. | Closed after the third scoped Codex review: exact resident input bytes and peak temporary bytes are separate no-worse dimensions and are never summed. |

## Fixed point

WP-SQ-067 is admitted for implementation as WP-SQ-068. There are no unresolved
critical or major findings. The likely null result—ordinary packed bitplanes
own the same additive factorization—remains a first-class acceptable outcome.
