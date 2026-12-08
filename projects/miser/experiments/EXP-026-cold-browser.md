# EXP026: unchanged full Chromium cold-resident comparison

Question: does the qualified EXP025 cold-resident WASM reduce the complete browser
footprint with unchanged UI/data/workload? Falsified for a repeatable whole-browser
improvement if either order-matched cold run does not beat warm on private peak;
report working set independently. Original250MiB private/working-set and500ms warm
query gates remain fixed. No guessed budget revision or exclusions.

Use exact EXP025 sparse warm/cold web-target binaries, same retained9bae application,
75 unchanged catalog packages/eight keys,905/332 archive imports,20 committed queries,
engine restart and all82 sampled normal phases. Original Chromium channel/headless
launch1280x800, requested100ms/tree500ms OS sampler, no flags/GC/diagnostic changes.
Four sequential fresh browsers ABBA (warm,cold,cold,warm); no simultaneous benchmark.
Reuse unchanged normal-post-binding producer: added role/target probes run only after
sampler terminal. Legacy report label EXP020 is disclosed in EXP026 provenance.

Staging is explicitly a composite lab artifact, not a production source build.
Rebuild only build-info/shell manifest/embedded worker manifest after installing
exact bound WASM/bindings; original service-worker template/app/data bytes stay
identical. Byte verifier proves integrity, not production source provenance. Separate
file-by-file staging inventory identifies9bae template,3ac20a62 WASM coordinator,
EXP024 frozen source and current lab coordinator. No consumer application adoption.

Validate raw samples/maxima/all82 phases/package order/counts/eight residents/imports/
20 queries/restart and actual sampler intervals; compare like artifacts within each
pair using existing Rust normal_processes checker. Preserve every PID/unknown/transient
and post-only binding boundary; no total correction or role subtraction. New ABBA
comparison verifies cross-variant unchanged app/data/archive/runtime/workload identity,
exact byte custody, source producer hashes, paired directions and fixed gates.

Preserve failed attempts/fresh outputs, all raw reports/samples/traces/logs/staging
metadata and binaries, compressed+expanded SHA256; test negative/failed budgets.
Review through six single-agent role lenses. Native requested bytes, WASM capacity,
OS private bytes and summed working sets remain distinct. No mobile/private Linux
or causality/immutable-floor claim. Phone is user-deferred; no hosted retry. Do not
adopt/default/merge/publish from this trial; MISER-012 stays in progress unless its
full original acceptance is proven, including250MiB and other remaining gates.

Protocol correction before final qualification: initial four completed browser runs
used Python gzip9 sizes in regenerated manifests. Their actual app/data/WASM bytes
and OS counters remain valid preliminary observations, but metadata did not match
the original Node gzipSync contract. Retain all four runs and both paired regressions;
use fresh final artifacts/ABBA paths with exact Node/zlib default gzip measurements
verified independently for all27 shell assets. Do not overwrite initial evidence or
select whichever set looks better. Initial clean-source guard failure and analysis
compile/type fix remain separate from measured runs.
