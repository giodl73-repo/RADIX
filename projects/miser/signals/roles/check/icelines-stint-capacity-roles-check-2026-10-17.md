---
skill: roles-check
topic: icelines-stint-capacity
date: 2026-10-17
roles_used: [layout, measure, safety, consumer, teach, keeper]
p1_count: 0
verdict: APPROVED
---

# EXP-003 experiment review

Artifact: actual pinned normalizer variants, repeated native window harness,
full semantic/normalized-JSON parity, validators/tests, raw results and tracking.
One agent applied six repo-local lenses; no independent reviewer claim.
Measurement source: 80605221eb50d97f501f80daf8c5e090fae11dc3.

## layout: capacity and equivalence

| ID | Finding | Severity | Section | Recommendation / disposition |
|---|---|---|---|---|
| L1 | Original direct construction retains spare stint capacity; cloning would erase it | P2 resolved | stints::parity / sample | Construct both from original source; clone exists only as an expected-value test fixture. |
| L2 | First-eight retained savings are 1,914,192 bytes, matching removed spare slots | P3 | raw first_eight samples | Report actual counters and capacity/used values; do not infer whole-engine savings. |
| L3 | Shrinking preserves public Vec type but adds reallocations | P3 | finalized / EXP-003 | Record extra calls/cumulative bytes and keep richer/direct-construction alternatives open. |

## measure: isolation and metric boundaries

| ID | Finding | Severity | Section | Recommendation / disposition |
|---|---|---|---|---|
| M1 | Harness excludes parsed source packages and does not implement actual BrowserEngine loading | P2 resolved | adapter README / report scope | Name normalized-repository window harness explicitly and keep end-to-end adoption separate. |
| M2 | First-eight and full-sweep construction have different final resident data | P2 resolved | sample / result table | Fix workload order, stage ninth before eviction, and label final eight separately. |
| M3 | Medians favor some operations but timing ranges overlap | P3 | raw timings / EXP-003 | Preserve all five runs per variant; no statistically established speedup claim. |

## safety: semantic and report correctness

| ID | Finding | Severity | Section | Recommendation / disposition |
|---|---|---|---|---|
| S1 | Basic GP/G/A/P checks from EXP-002 are insufficient for candidate parity | P2 resolved | stints::parity | Compare every SeasonStats field and complete sorted identity/stats JSON on all 75 packages. |
| S2 | Paired digests alone would miss drift between rounds | P2 resolved | stints::validate / negative tests | Check query checksums and normalized hashes across variants and repetitions; tested corruption paths. |
| S3 | Empty stint vector test is a low-level capacity fixture, not builder acceptance proof | P3 | stints tests | Keep empty/single/multiple semantic tests distinct from real normalized corpus validation. |

## consumer: adoption and API impact

| ID | Finding | Severity | Section | Recommendation / disposition |
|---|---|---|---|---|
| C1 | No public type/accessor change is required by this candidate | P3 | finalized | Preserve all fields and API; perform actual engine integration before adopting. |
| C2 | Normalized serialization is not source package interchange/export | P2 resolved | snapshot / README / EXP-003 | Label output correctly; source export/revision/refresh parity remains a real-engine gate. |
| C3 | Native base-data result does not cover richer reports or WASM/Chrome | P3 | MISER-004 | Keep native rich-report, WASM linear/serialization and unchanged browser acceptance gates pending. |

## teach: honest tradeoff explanation

| ID | Finding | Severity | Section | Recommendation / disposition |
|---|---|---|---|---|
| T1 | Retained/peak bytes fall while cumulative requested bytes rise | P3 | EXP-003 tables | Explain live bytes versus allocation traffic; publish both. |
| T2 | Query and serialization allocations are unchanged despite lower resident storage | P3 | raw query_20 / normalized_serialization | Do not claim every allocation or operation improves. |
| T3 | Final-eight serialization median is slower while construction median is lower | P3 | EXP-003 timing table | Show all timings and overlapping variation; retain regressions rather than cherry-picking. |

## keeper: evidence and tracking

| ID | Finding | Severity | Section | Recommendation / disposition |
|---|---|---|---|---|
| K1 | Representative run must identify clean measurement source | P3 | 80605221 source / raw provenance | Source is committed and clean; lock/source/corpus hashes preserved. |
| K2 | Closing native lab task must not close production adoption | P3 | MISER-009 / MISER-004 | Mark only measured experiment complete; adoption remains planned. |
| K3 | Hosted Linux CI remains an account billing gate | P3 | MISER-008 | Local checks are evidence; do not claim hosted CI or browser validation passed. |

## Synthesis

Six roles; 18 findings. Open P1: 0; open P2: 0; resolved P2: 6; P3 notes: 12.
Verdict: APPROVED for the measured native lab experiment, not production adoption.
Top finding: lower retained/peak normalized storage is established, while extra
reallocations and unmeasured end-to-end native/WASM behavior prevent a general
performance or browser-budget claim.
Consensus: layout and measurement reject cloned/pre-compacted baselines; safety
and consumer require real engine native/WASM/export validation before adoption.

Three amendments applied:
1. Measured direct construction only and labeled exact resident/parsed-source boundaries.
2. Required full normalized field/JSON parity plus across-round hash/checksum checks.
3. Preserved allocation traffic and every timing result, including slower medians,
   and separated measured MISER-009 from pending production MISER-004.

Validation: 9 main lab tests and 6 adapter tests pass; fmt and clippy with warnings
denied pass. Full real-corpus parity covers 48,674 normalized rows; five samples per
variant use fresh processes and alternating order. Retained report validates.
Source package hashes/corpus are pinned. No consumer source changes; hosted Linux
and WASM/browser results are not claimed.
