# EXP-003 actual engine integration

Candidate source: IceLines `c4232db05168c8f6c14853e84de2ac39ddb52953`.
Native control source: `663c4f2909905c9e1d3258e26478d36355d30f4a`.
Retained WASM control source: `75e6ba9709e31e2cdeed633958f923f0ae36c01d`.
The control revisions have identical Rust engine/normalization/source/query and
browser runtime source files. Candidate changes only common builder finalization
and adds a regression test. Source/export schemas and public types stay the same.

Measurement source: MISER `74a1d74` (full revisions are in native raw reports).
All three native pairs report a clean measurement checkout. Native sidecar binds
candidate source by an explicit generated manifest and locked dependencies.
All 100 non-consumer dependency records (versions, sources and checksums) match
the control adapter lock. This is actual BrowserEngine library code with MISER
requested-byte instrumentation, not a production CLI binary or process RSS.

## Actual native BrowserEngine

Three fresh-process pairs, AB/BA/AB, unchanged 75-package catalog and ordering.
All pairs agree on requested bytes and call counts. Every package has matching
actual engine revision, canonical source export and complete skater/goalie query
results across variants (two minimum-zero queries per package, including metadata
and row order). Full native normalized-field parity was established in EXP-003.

| Workload / metric | Control | Candidate | Reduction |
|---|---:|---:|---:|
| First eight, retained requested bytes | 20,479,341 | 18,565,149 | 1,914,192 (9.35%) |
| First eight, construction peak bytes | 21,278,653 | 19,400,413 | 1,878,240 (8.83%) |
| Full 75 sweep, final-eight retained bytes | 12,660,316 | 11,301,532 | 1,358,784 (10.73%) |
| Full sweep, construction peak bytes | 23,255,110 | 21,196,438 | 2,058,672 (8.85%) |

First-eight calls rise 247,274 to 252,971; full-sweep calls rise 1,857,224 to
1,901,608. Cumulative requested bytes also rise. Native load timings vary; this
experiment establishes retained/peak allocation reduction, not a statistical speedup.
Input buffers/file I/O remain outside both allocation scopes. Internal realloc
copy overlap and allocator metadata are not visible. See the original measurement
contract for these requested-byte counters.

Raw pairs: `exp003-integrated-native-{1,2,3}-{control,candidate}.json` in this directory.

## Actual distributed WASM

[Raw five-pair report](exp003-wasm-engine-001.json). Fresh Node processes and real
browser-release bindings; no GC intervention. Every package's revision, canonical
export and complete query results match across all ten runs.

| Linear-memory capacity | Control | Candidate | Reduction |
|---|---:|---:|---:|
| Initial bytes | 1,245,184 | 1,245,184 | 0 |
| After first eight loads/queries/exports | 16,449,536 | 15,269,888 | 1,179,648 (1.125 MiB) |
| After full 75 sweep | 17,891,328 | 16,711,680 | 1,179,648 (1.125 MiB) |

WASM linear memory is allocator high-water capacity, not live requested bytes or
Chrome memory. This Node-hosted sweep does not reproduce browser archive/restart
acceptance. WASM SHA-256 and clean artifact build-info are retained in each sample.

## Functional evidence and remaining gates

- 1,237 selected core/data/WASM tests and doc-tests pass with serialized compilation.
- 163 browser unit tests pass.
- Candidate artifact verification loads all 75 packages and tests eight-window limits.
- Offline close/reopen passes; viewport/export/keyboard/retry verification passes.
- 44 fresh native loader / native parity integration tests pass.
- Freshly generated native-loader goldens match 270 WASM cases, 33,613 full rows and 90 empty results.
- Retained native goldens separately pass the same case/row counts.
- Two full browser pairs complete with all required phases; see the table below.

Two earlier parallel native test builds encountered Rust 1.95 delayed import-resolution
internal compiler errors, including a fresh non-incremental target. The serialized
rerun passed. This records the observed recovery, not a diagnosed compiler root cause.
Physical Android testing remains deferred. Hosted CI is an account-billing gate;
no publication or full 250 MiB browser acceptance is claimed by these component results.

## Whole-Chromium process counters

Same host, Chromium 153.0.8010.12, original sampler/launch settings, 75 packages,
eight resident windows, identical archive (905 regular / 332 playoff rows), 20 warm
queries and restart. Order: control, candidate, candidate, control. Every run is
complete with no missing sampled phases. No forced GC, workload reduction, resource
waiver or baseline subtraction. Compilation finished before these measurements.

| Run | Peak private MiB | Peak summed working-set MiB |
|---|---:|---:|
| control-1 | 390.3125 | 694.6641 |
| candidate-1 | 382.6094 | 675.7109 |
| candidate-2 | 388.3477 | 692.3125 |
| control-2 | 391.9844 | 696.9844 |

Candidate private peaks are lower by 7.7031 and 3.6367 MiB in these two pairs.
Two pairs do not establish a statistical general effect; browser variation remains
material. Both private and summed working-set observations exceed the unchanged
250 MiB criterion in all four runs. The overall resource gate remains failed.
Summed working sets can double-count shared pages, and sampled maxima can miss
transient spikes; no exact physical-memory claim is made.

[Custody manifest](exp003-integration-custody.json) links every raw report and
compressed process trace, artifact identity, archive digest, browser version and
uncompressed-log hashes. All outcomes, including the compiler failure, are retained.
Full traces stay in the private lab; the consumer PR contains a bounded public summary.

## Consumer PR and final source custody

[IceLines PR #110](https://github.com/giodl73-repo/ICELINES/pull/110), final branch
head `5f943f22a76b17daabc7a714da6ec6732ffa7753`, is open for review. It is not merged.
The production portion of season_stats.rs matches measured candidate c4232db0
exactly (SHA-256 b02da454b9163244148fe04da213f1b8e9b6fa4fe8e9688cdd44cc85bc70fdeb).
Final edits corrected a test fixture's totals and added trace/review documentation;
the focused regression test passed again. Affected production-library clippy with
warnings denied and formatting pass. The private lab adapter has seven passing
tests, including generated-manifest and malformed-fingerprint rejection checks.

The consumer and lab role reviews approve this scoped optimization with external
acceptance conditions. CI/account billing, physical Android and the overall 250 MiB
criterion are still open. MISER-004 stays in progress through adoption/release gates.

CI distinction: [publication snapshot](exp003-ci-publication-snapshot.json) records public IceLines checks running with successful checks already present. Private MISER CI run 39090468391 was rejected before steps for billing. These are separate outcomes; public CI is not claimed complete.
