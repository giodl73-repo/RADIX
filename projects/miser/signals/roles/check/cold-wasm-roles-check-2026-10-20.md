---
skill: roles-check
topic: cold-wasm
date: 2026-10-20
roles_used: [layout, measure, safety, consumer, teach, keeper]
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# EXP025 source/protocol review

Six single-agent lenses, not independent reviewers; all selected for target layout,
measurement boundaries, exact-byte parity and adoption/custody conditions.

|Lens|Finding|Severity|Remedy|
|---|---|---|---|
|layout|wasm32 layout differs from native|P3|Compile real wasm32 original profile; no native percentage extrapolation|
|layout|Capacity is not requested live heap|P2 resolved|Observe exact InitOutput.memory, aligned monotonic pages and after-free bytes|
|layout|Heap from another instance contaminates scope|P2 resolved|36 fresh processes/one instance each for lifecycle/8/75|
|measure|Node is not a browser runtime|P3|Node preliminary screen only; original Chromium500ms/250MiB remains|
|measure|Changing JS could affect capacity/latency|P2 resolved|Exact web binding copied byte-for-byte, direct init exports, no rewriting|
|measure|Repetition need not be bit-exact capacity|P3|Retain ranges/all pairs; each cold pair must pass20% screen|
|safety|JS import serialization differs from Rust|P2 resolved|Rust fixtures SHA-match native import revisions; compare all95 states|
|safety|Query workload can drift|P2 resolved|Exact historical/native requests function body and20-config oracle|
|safety|Hidden source/lock/tool changes invalidate build|P2 resolved|Frozen snapshot hashes, clean coordinator, pinned Rust/bindgen/original lock|
|consumer|Full lifecycle includes failure/unloaded states|P3|Native equality and exact stage sequence; no phase omission|
|consumer|Selection must preserve every result row|P3|20 full query digests per selected window/native baseline|
|consumer|No production/preview change|P3|Source snapshot only; actual application untouched|
|teach|Successful validation can contain failing budgets|P3|Report valid data and qualification flags separately; simulated budget audit|
|teach|Free does not imply OS/linear shrink|P2 resolved|Monotonic capacity and equal after-free; no release claim|
|teach|Timing is elapsed wall time|P3|Node performance.now rounded ns; no CPU-tick claim|
|keeper|Raw known-baseline preflight is not new candidate|P3|Retained restored9bae preflight labeled separately|
|keeper|Capture source before representative runs|P3|Commit/freeze coordinator, fresh paths, all raw positive/negative archives|
|keeper|External/remaining gates cannot be waived|P3|Native/WASM success separate from browser/mobile/private Linux/adoption|

Roles6; P1:0; P2:7 resolved; P3:11. APPROVED-WITH-CONDITIONS for collection.
Top finding: use actual browser bytes and independent fresh memory scopes.
Consensus measure/safety/layout requires immutable binding/source identities and
complete native parity. Amendments:1 exact untouched web binding/direct memory;
2 Rust import fixtures/native20-query oracle;3 fresh processes/aligned phase-complete
capacity with independent checker.64 lab tests/strictClippy pass. Retained baseline
preflight matches95 native states including imports; new four-way builds/captures completed. No browser/default/adoption claim.

## Completed evidence review

The same six lenses reviewed all36 raw captures and exact native/query/build/binding
identities, generated summary,19 actual-report mutation outcomes and4 replay guards.
All12 full lifecycle replays match95 native states; both independent windows retain
all20 query digests at16 selections. All18 findings and3 amendments above remain
addressed within this scope. Layout notes sparse cold lifecycle10.0625MiB exceeds
default cold9.375MiB, despite both beating their own warm baselines; no universal
sparse claim. Measure confirms all3 paired runs meet20% screen and original browser
metrics remain separate. Safety confirms actual bytes independently hashed, unchanged
webJS, preserved failed-operation state and all corruptions rejected. Consumer
requires full original Chromium measurement before adoption; normalizer-sharing
condition stays explicit. Teach separates valid simulated budget failures from actual
positive captures and elapsed time from CPU ticks. Keeper verifies281 exact archives,
initial preflight failure disclosure, two audit passes, source commits and in-progress
MISER-012.64 all-target tests/strictClippy pass. APPROVED-WITH-CONDITIONS for
private WASM evidence and subsequent browser trial only; no rollout approval.
