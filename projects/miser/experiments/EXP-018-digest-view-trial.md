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


## Revision B: semantic failures found after initial checks

Initial candidate0bafb033 passes170 units and seven browser checks, but explicit
SharedView/custom-iterator and ShadowView/overridden-getter examples hash different
bytes than the original constructor-copy helper. Raw mismatch hashes retained in
target/exp018-initial-semantic-regressions.json. Do not adopt this candidate.
The first normal pair had already started: control385.671875MiB, initial candidate
390.41796875MiB. Both full raw runs retained; the orchestrator stops after that
candidate's completed report (explicit collector exit42), not a browser failure.
No subsequent initial-candidate runs. Neither run is relabeled as revised evidence.

Revised candidate caches intrinsic TypedArray buffer/offset/length getters, validates
the view via intrinsic at (including detached/out-of-bounds RAB), and preserves the
original constructor-copy fallback for shared/cross-realm storage. This avoids
iterator/accessor changes while keeping exact ordinary view bounds. Two new Node
and actual-browser semantic groups cover subclass and resizable bounds. Re-run
all focused browser checks, then a FRESH four-run normal ABBA set with revised labels.
Same predeclared repeated10MiB criterion and unchanged250MiB requirement.


## Revision C: browser resizable-buffer rejection

Revised candidate a603eb05 passes172 Node tests but actual Chromium rejects its
valid empty resizable-buffer view: WebCrypto requires a non-resizable input view.
The original helper accepted it via constructor copy. Original failed browser
report retained as exp018-revised-digest-semantics.json; no revisionB normal runs
were started. The fallback must cover resizable ArrayBuffers too, using the
intrinsic resizable getter so overridden properties cannot alter the decision.
RevisionC keeps the no-extra-copy path only for fixed ordinary buffers, and adds
a real-browser/Node resize-after-invocation fixed-fallback case. Fresh four-run
ABBA uses final-candidate only after all semantic/functional gates pass.


## Measured decision

Final C normal ABBA private peaks391.12109375/393.0/420.58203125/383.19140625MiB.
Both pairs miss the repeated10MiB improvement criterion (observed changes+1.87890625
and+37.390625MiB candidate minus control). Candidate rejected/reverted at9bae39fd.
Restored172 units/typecheck, ten actual-browser semantic cases and all four focused
browser suites pass. Exact original acquisition.js and all other application/data/
WASM assets match the control; only three build/offline metadata files differ.
Keep raw six normal runs, initial semantic mismatches, failed RAB browser report,
all candidate/restored checks and source. Do not infer a general regression cause
or adopt based on removal of cumulative JS allocation alone.250MiB still fails.
