---
skill: roles-check
topic: icelines-engine-integration
date: 2026-10-17
roles_used: [layout, measure, safety, consumer, teach, keeper]
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# icelines-engine-integration review

One agent applied the named repo-local lenses; no independent reviewer claim.
Artifact: shared builder optimization, regression test, actual native/WASM/browser
measurements, functional validation and trace records. Selection and findings follow.
Measured consumer: c4232db05168c8f6c14853e84de2ac39ddb52953. The final production
portion of season_stats.rs matches that point exactly (SHA-256
b02da454b9163244148fe04da213f1b8e9b6fa4fe8e9688cdd44cc85bc70fdeb).
Later changes correct a test fixture's totals and add documentation; focused test rerun passes.

## layout: representation equivalence

| ID | Finding | Severity | Section | Recommendation / disposition |
|---|---|---|---|---|
| L1 | Actual engine owns more than normalized repository harness | P2 resolved | integration results | Report 9.35% actual native engine separately from 11.27% normalized-only result. |
| L2 | Compaction adds reallocations despite lower retained/peak bytes | P3 | allocation counts | Keep the traffic tradeoff and avoid categorical container rules. |
| L3 | Public Vec, payload widths and values stay stable | P3 | consumer patch | No packing, narrowing or hidden full-row materialization. |

## measure: provenance and metrics

| ID | Finding | Severity | Section | Recommendation / disposition |
|---|---|---|---|---|
| M1 | Local source override could alter dependency resolution | P2 resolved | consumer build / lock receipt | Freeze non-consumer records and embed source/manifest/lock hashes; 100 records match. |
| M2 | WASM linear capacity is not requested live bytes or Chrome RAM | P2 resolved | integration tables | Separate units/scopes and preserve raw observations. |
| M3 | Browser sample size is two pairs and target still fails | P3 | browser custody | Publish both orders and all failed target comparisons; no statistical claim. |

## safety: checks and meaning

| ID | Finding | Severity | Section | Recommendation / disposition |
|---|---|---|---|---|
| S1 | Malformed semantic fingerprints must not satisfy comparison | P2 resolved | report validator | Require revision, two cases and valid export/query digests; negative test added. |
| S2 | Strong parity spans fields, JSON and actual engine results | P3 | EXP-003 / integration | Keep full normalized parity, 75 actual package exports/results and 270 fresh cases. |
| S3 | Manifest helper first panicked when adding a missing TOML key | P2 resolved | consumer.rs | Use safe insertion and a generated-manifest roundtrip regression; real build succeeds. |

## consumer: real deployment boundaries

| ID | Finding | Severity | Section | Recommendation / disposition |
|---|---|---|---|---|
| C1 | Native sidecar is actual engine library, not the whole native CLI process | P3 | scope | Retain the explicit scope and input-buffer exclusion. |
| C2 | Node WASM results do not establish phone memory | P3 | WASM report | Keep physical Android deferred and separately tracked. |
| C3 | Local verified candidate is not merged/deployed adoption | P3 | MISER-004 | Keep task in progress and consumer PR/release state explicit. |

## teach: interpretable lessons

| ID | Finding | Severity | Section | Recommendation / disposition |
|---|---|---|---|---|
| T1 | Savings change across normalized, actual engine, WASM and browser layers | P3 | results | Show each measurement without multiplying one percentage across layers. |
| T2 | Deterministic byte counts and noisy timing/process counters need different claims | P3 | raw pairs | Retain exact allocation bytes plus exploratory browser/timing outcomes. |
| T3 | Meaning must survive all missingness, ordering and export paths | P3 | functional checks | Tie the memory lesson to preserved semantics, not only smaller size_of. |

## keeper: custody and follow-up

| ID | Finding | Severity | Section | Recommendation / disposition |
|---|---|---|---|---|
| K1 | Failures and traces need durable evidence without bloating source | P3 | custody manifest | Keep deterministic gzip logs/traces and raw SHA-256 receipts. |
| K2 | Final PR adds test/docs edits after measured code point | P2 resolved | runtime SHA receipt | Production prefix matches measured source; focused corrected fixture test passes. |
| K3 | CI/billing and portfolio integration are separate unfinished work | P3 | MISER-008 / TRACKER intake | Do not close broad adoption or portfolio work from this local experiment. |

## Synthesis

Six roles; 18 findings. Open P1: 0; open P2: 0; resolved P2: 6; P3 notes: 12.
Verdict: APPROVED-WITH-CONDITIONS for review of this scoped performance change.
Actual native/WASM component savings and paired browser observations are retained. Keep MISER-004 open through consumer review and external acceptance gates.

Three amendments applied:
1. Strengthened semantic/serialization checks and corrected the final regression fixture.
2. Recorded source/lock provenance and separate native, WASM and whole-browser metrics.
3. Preserved every run and compiler failure; kept CI, phone and overall resource gates open.

Validation: selected native core/data/WASM suites pass 1,237 tests/doc-tests;
44 native-loader integration tests pass; fresh native/distributed-WASM parity passes
270 cases (33,613 full rows, 90 empty results); 163 browser units, artifact checks,
offline reopening and viewport/export/keyboard/retry pass. Final focused fixture test
passes; affected production library clippy denies warnings. Three native pairs,
five WASM pairs and two browser pairs are retained. No runtime launch/sampler flags,
workload, forced GC or budget changes. The initial parallel compiler failures are
retained; serialized compilation passes without asserting a compiler root cause.

Hosted CI is not claimed passed. The 250 MiB whole-browser gate fails all four
browser runs. Physical Android stays deferred. Approval covers a reviewable local
optimization, not completed full-resource or production-origin acceptance.
