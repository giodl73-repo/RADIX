# EXP018: view-based digest trial

Hypothesis: removing the extra JS input clone preserves every hash input/snapshot
semantics and improves full-workload private peaks repeatably. EXP017 observed
11.07382MiB copy inputs by8 and84.05796MiB cumulative through imports, not OS savings.

Build clean control and candidate sparse artifacts with the standard pinned builder.
Only digest input handling changes: exact ordinary ArrayBuffer view with byteOffset/
byteLength; SharedArrayBuffer inputs still copy to ordinary storage. Keep SHA256,
every transport/canonical/context validation, main recovery bytes, staging transfer,
Rust validate-before-eviction, sources/residency and query/export behavior unchanged.

Before measuring require Node and actual-browser known hashes, nonzero-offset views,
zero length, caller mutation and transfer after invocation, shared-buffer fallback,
input attachment and rejected digest propagation. Verify component behavior without
pretending WebCrypto's native snapshot is removed. Run browser units/typecheck and
focused catalog/refusal/recovery/export suites on the actual candidate artifact.
Retain failures. No tracing/dumps/observer/GC in normal memory controls.

Four fresh normal runs in control/candidate/candidate/control order, original
Chromium153 launch,1280x800, Windows100ms requested/500ms discovery sampler,75 ordered
packages/eight residents/both905/332 imports/20 queries/restart. Keep every sampled
phase, source/build/input hashes and exact reports/samples. The fixed250MiB target
is independently checked and never waived/subtracted. No physical Android claim.

Predeclared adoption criterion for this trial: both AB and reverse BA pairs must
improve private peak by at least10MiB, with all functions/inputs preserved. Otherwise
reject/revert the application trial in this pulse, retaining tests/probes and all
component/negative evidence. This threshold guards against previously observed
browser variation; removing cumulative allocation alone is not a full-browser win.
No PR merge/publication or default sparse-store adoption. No new hosted CI retry.
