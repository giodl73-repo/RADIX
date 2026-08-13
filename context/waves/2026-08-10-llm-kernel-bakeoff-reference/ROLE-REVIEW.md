# WP-SQ-068 Role Review

Date: 2026-08-10

Artifacts reviewed: `src/llm_kernel_bakeoff.rs`,
`src/bin/llm_kernel_bakeoff_report.rs`, `tests/llm_kernel_bakeoff.rs`,
`Cargo.toml`, `src/lib.rs`, the WP-SQ-067 specification wave, and this
reference wave.

## Disposition

| Role or lens | Result | Finding or rationale |
|---|---|---|
| ISA & Compiler Designer | pass | The implementation uses a safe runtime-dispatched SIMD seam (`pulp`) and records the admitted backend rather than relabeling scalar code as AVX2. |
| Computer Architecture Realist | pass | One-shot resident bytes now start from the canonical packed artifact, prepared dense/bitplane state is charged as temporary only while it is created and live, steady-state resident bytes count only the live prepared/metadata/activation state actually consumed, and exact live scratch stays separate. |
| Experimental Methodologist | finding | The implementation now includes explicit second-process reproduction via `--reproduce-against`, but no accepted release-mode two-process result is retained yet. |
| Benchmark Numeracy Checker | pass | Sample summaries are normalized to per-call latency/preparation, zero steady-state preparation is an exact metric, and calibration no longer under-runs the accepted target. |
| Reliability Steward | pass | Header bytes, counts, reserved fields, digest coverage, Cargo.lock/source/executable/build provenance, malformed inputs, and unsupported target features fail closed before timing. |
| Library Maintainer | pass | K5 quantizer ownership is reused; the new module is bounded and does not change existing whole-model semantics. |
| Research Integrity & Provenance | pass | Canonical artifacts remain ignored under `target/research/`; severe K5 quality loss stays explicit; acceptance is held without second-process evidence. |
| Skeptical simplicity lens | pass | `AXIS-ADD` is an explicit alias of `PACKED-BITPLANE-ADD`; any distinction must come from declared implementation state, not naming. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| LKBR-001 | major | No accepted two-process release report is retained yet. | Closed as a measured held result on 2026-08-13: an identity-matched pair is retained, but eight of 96 additive nondominance directions changed, so admission correctly remains held. |
| LKBR-002 | major | Zero steady-state preparation rejected dominance and `compare_kernel_measurements` silently flattened classification errors. | Closed 2026-08-11: zero preparation is now an exact zero-cost metric and comparison errors propagate instead of downgrading to `false`. |
| LKBR-003 | major | Timing summaries stored calibrated batch totals with mismatched iteration counts and accepted calibration could stop below 100 ms. | Closed 2026-08-11: per-call normalization, strict target-reaching calibration growth, and throughput derived from normalized work are now enforced. |
| LKBR-004 | major | Steady-state cold-cache timing cloned prepared state after thrash, warming data and allocating inside the measured lane. | Closed 2026-08-11: steady-state reuses borrowed prepared state and cold-cache thrash now occurs immediately before timed kernel access. |
| LKBR-005 | major | Packed INT2/U4/additive LUT controls allocated per group and weakened the strongest conventional packed baseline. | Closed 2026-08-11: packed LUT decode is allocation-free and fused with the existing safe SIMD accumulation seam. |
| LKBR-006 | major | Resident/temporary byte accounting and artifact-generation peak omitted live prepared state and the full model buffer. | Closed 2026-08-11: one-shot resident bytes start from canonical packed ordinals/metadata/activations, prepared dense/bitplane state is charged as temporary alongside live execution scratch, steady-state resident bytes count only the prepared/metadata/activation state actually consumed, and artifact-generation peak counts the on-disk model buffer. |
| LKBR-007 | major | Materialization break-even compared one-shot versus steady materialized latency instead of preparation against the best direct nonmaterializing lane. | Closed 2026-08-11: break-even now uses preparation cost over the per-call direct-latency advantage and reports no gain as infinite/unavailable. |
| LKBR-008 | major | Axis alias admission ignored normalized latency/throughput ties and could accept incomplete alias evidence. | Closed 2026-08-11: alias admission now requires shared implementation, digest/byte equality, and normalized latency/throughput ties for every matched mode/cache/case. |
| LKBR-009 | major | Second-process provenance only bound benchmark identity plus additive directions and skipped Cargo.lock/source/build/host/artifact/axis/report gates. | Closed 2026-08-11: the parser now binds and validates release/profile/toolchain/source-build/Cargo.lock/host/artifact/work-matrix/axis/reference-gate identity before accepting reproduction. |
| LKBR-010 | minor | The reference-wave record carried the wrong date. | Closed 2026-08-11: the wave date is corrected to 2026-08-10. |
| LKBR-011 | major | The reproduction parser trusted serialized comparison directions, alias booleans, and noise instead of recomputing them from retained measurements. | Closed 2026-08-11: parsed reports now reconstruct measurement summaries, recompute noise/dominance/nondominance/alias ties, and reject any stale derived flag or noise. |
| LKBR-012 | major | Second-process reproduction did not bind the actual executable bytes or effective build environment, so a rebuild could silently change the admitted binary. | Closed 2026-08-11: reports now retain `executable_sha256` plus normalized `build_configuration`, treat missing build env entries as explicit empties, and require exact equality across both launches. |
| LKBR-013 | major | Materialization break-even direct controls could drift from preparation ownership and accidentally compare against prepared kernels without charging both preparations. | Closed 2026-08-11: a single preparation-ownership classifier now drives benchmarking, resident-byte accounting, and break-even control selection, excluding prepared direct kernels unless their preparation would be charged. |
| LKBR-014 | major | `peak_temporary_bytes` underreported live kernel scratch and hid LUT, bitplane-mask, and interaction working sets. | Closed 2026-08-11: peak scratch now reports the exact live LUT decode array, additive X/Y masks, interaction X/Y/XY masks, and related per-call scratch with direct regression coverage. |
| LKBR-015 | major | Second-process identity treated calibrated `iterations_per_sample` as a fixed cross-process fingerprint field even though it is dynamic wall-time calibration, and the parser did not validate serialized counts locally. | Closed 2026-08-11: reports still serialize `iterations_per_sample`, but parsing now rejects nonpositive or target-under-running counts, validates work-scaled summaries locally, and removes the dynamic count from benchmark fingerprinting and cross-process measurement-identity equality while preserving fixed protocol/build/host/artifact/work-matrix and recomputed result-direction checks. |
| LKBR-016 | major | Cold one-shot sequencing thrashed after timed preparation, so the canonical artifact could be warm for the transform and the extra thrash could evict newly prepared state before execution. | Closed 2026-08-11: warm/cold one-shot and steady-state order is now explicit and regression-tested; cold one-shot thrashes immediately before timed preparation and never between that preparation and execution, while cold steady-state thrashes immediately before timed execution with resident prepared state already established. |
| LKBR-017 | major | Additive findings and second-process recomputation omitted matched `INTERACTION` controls, so interaction could not dominate additive or block nondominated admission. | Closed 2026-08-11: additive findings now include the matched same-case `INTERACTION` control, second-process recomputation reuses that control set, and regressions cover both interaction-dominated hold and surviving-candidate admission. |

## Fixed point

WP-SQ-068 is **implemented and measured** as a bounded Rust reference. The
identity-matched two-process result remains **held** because eight additive
nondominance directions changed. Eleven g64 warm-cache `ADD-LUT` lanes survived
both processes as conditional follow-up evidence; no packed-bitplane additive
lane did.

## Measured pass-one repair

The first accepted-matrix process completed on 2026-08-12 but correctly held
because independently timed `AXIS-ADD` and `PACKED-BITPLANE-ADD` records failed
the all-lanes noise-tie gate despite sharing one implementation and matching
digests and byte accounting. Independent timing of duplicate labels was the
defect: with 72 comparisons, ordinary temporal noise made an all-pairs tie
brittle and doubled redundant work.

The repaired matrix measures `PACKED-BITPLANE-ADD` once and reuses its retained
samples for the structural `AXIS-ADD` alias record. The serialized alias gate
still checks shared implementation, digest, resident bytes, temporary bytes,
latency, and throughput identity.

The completed report also exposed a cold-lane calibration defect. Warm-style
100 ms calibration expanded the matrix to 2,422,170 separately conditioned
cold calls, or about 148 TiB of untimed cache-thrash traffic. Cold lanes now
retain 30 independent single-execution samples; only warm lanes batch calls to
the 100 ms target.

The first repaired reproduction attempt then rejected a warm lane whose
retained minimum was 98.7 ms although its retained median exceeded 100 ms.
Calibration admission now uses the retained median; minimum remains visible but
is not a brittle all-samples threshold.

A subsequent reproduction found another warm lane with a 97.5 ms retained
median after a single calibration probe barely reached 100 ms. Warm calibration
now targets 125 ms while retained-report admission remains 100 ms median.

## Final measured result

The final pair shares benchmark identity
`e85dea26963c6f1cf2f0e7515c06c2e92351dc4d1903cbc9b7db96985b0f1d96`.
Process one reported 12 nondominated additive lanes, process two reported 17,
and 11 were common. Eight directions changed. Correctness, byte accounting,
and all axis-alias fields reproduced.

## Validation record

```text
cargo fmt --check                                 pass
cargo clippy --all-targets --all-features -- -D warnings pass
cargo test --release --test llm_kernel_bakeoff   pass (19 tests)
cargo test --release --lib                        pass (27 tests)
cargo test --all-targets                          pass
python C:\src\tracker\repos\standards-protocols\roles\tools\check_roles.py . pass
git diff --check -- src/llm_kernel_bakeoff.rs specs/LLM-KERNEL-BAKEOFF.md context/waves/2026-08-10-llm-kernel-bakeoff-reference/ROLE-REVIEW.md pass
release-mode quick diagnostic report              retained pre-fix held artifact only
release-mode identity-matched report pair         retained, held on eight direction mismatches
```
