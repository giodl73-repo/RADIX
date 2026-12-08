---
skill: roles-check
topic: icelines-lifecycle
date: 2026-10-18
roles_used: 6
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# EXP-006 mutable sparse lifecycle review

Scope: private native mutable row/window harness. Reviewed sparse_lifecycle.rs,
allocator getter, experiment spec, 10 raw samples / 3,000 checkpoints, custody,
EXP-006 evidence, doctrine/pulse/tracker and earlier limitations. One agent applies
six repository role lenses; no claim of independent reviewers or consumer approval.

Selection: layout for back-reference/padding/growth costs; measure for counter
boundaries and diagnostic timing; safety for relocation and mutation checks;
consumer for missing repository behavior; teach for honest bounded interpretation;
keeper for immutable provenance and unfinished integration.

| ID / role | Finding | Severity / state | Reference | Remedy / remaining condition |
|---|---|---|---|---|
| L1 layout | Owner metadata and retained table growth can erase static savings | P2 resolved | Owned<T> / report | Measure actual typed entry sizes, capacities and complete owned allocations; final saving 30.85% in this changed harness |
| L2 layout | Removing live records does not release vector capacity | P3 documented | checkpoints / drop test | Distinguish capacity retained while alive from orphan records; drop entire owner to test zero |
| L3 layout | Sparse lifecycle is a new representation, not EXP-004 tables | P3 documented | separate module / evidence | Keep prior reports unchanged; no comparison of earlier percentages as identical workloads |
| M1 measure | Mid-run observations must not reset peak or allocate reporting buffers | P2 resolved | allocator getter / sweep | Read-only Relaxed load, preallocated observation Vec, one uninterrupted mutation scope |
| M2 measure | Reporting allocations could contaminate or hide the drop result | P2 resolved | stack digest / after_drop | Drop verification uses fixed-size digest; allocate reporting String only afterward, no byte subtraction |
| M3 measure | Inline diagnostic count scan differs from sparse table-length reads | P3 retained | payload_counts / timing notes | No mutation speedup claim; elapsed includes asymmetric diagnostic work |
| S1 safety | Payload and hot-row swaps can leave owner/slot/key references stale | P2 resolved | release/remove/moved_row/validate | Repair both directions; exact reference checks after 1,200 mixed operations and all real-window transitions |
| S2 safety | Slot-width errors after release could partially destroy replacement | P2 resolved | precheck / checked_after_remove | Check all eight table lengths before mutation; boundary tests; do not promise panic/OOM rollback |
| S3 safety | Malformed capacity arithmetic can overflow the checker | P2 resolved | checked capacity fold / negative tests | checked_mul/checked_add reject overflow, impossible bounds and live-count drift |
| C1 consumer | Harness stages nine windows; actual repository LRU differs | P3 adoption gate | refresh/sweep / README | State outer policy; verify actual repository eviction/roster/fetched-report cascade separately |
| C2 consumer | No identity, roster, contract, export/revision or real query integration | P3 adoption gate | scope / MISER-010 | Keep actual consumer/backend/native/WASM acceptance open |
| C3 consumer | Mutable store is not connected to EXP-005 lazy facade | P3 adoption gate | separate typed tables / migration design | Adapt facade and actual readers with parity before considering backend switch |
| T1 teach | Four stable sweeps do not prove arbitrary-input boundedness or all leaks | P3 documented | EXP-006 bounds | State precise workload/observed capacities; zero refers only to scoped requested allocations |
| T2 teach | Synthetic rich transitions could be mistaken for fetched reports | P3 documented | input generation / evidence | Label generated enrichment; do not claim EXP-005 actual-cache coverage in this benchmark |
| T3 teach | Peak varies despite stable end-state allocation | P3 retained | five raw peak pairs | Publish all peak ranges, not a deterministic best peak; no RSS/WASM/browser inference |
| K1 keeper | New counter touches shared instrumentation boundary | P3 reviewed | src/allocator.rs | Getter adds no unsafe code; Scope::start reads through same getter; forwarding contracts unchanged; root allocation tests pass |
| K2 keeper | Native lifecycle completion is weaker than task acceptance | P3 tracked | tracker MISER-010 / pulse09 | Task remains in-progress, latest artifact updated while earlier evidence remains linked |
| K3 keeper | Evidence must retain source/build/report provenance | P3 documented | clean b552712 / custody | Immutable raw report and code/lock/executable hashes; no consumer datasets redistributed |

Roles reviewed: 6. P1: 0. P2: 6 resolved, 0 open. P3: 12 documented,
retained or tracked. Verdict APPROVED-WITH-CONDITIONS for native lab evidence.
Top finding: correct dense mutation requires back-references and capacity costs;
these are now measured but actual repository behavior remains unverified. Safety
and layout agree record/slot bijection is essential. Measure and teach agree
elapsed time and whole-browser acceptance cannot be inferred from this result.

Three amendments incorporated:
1. Repair both payload slots and row-owner/index references, prechecking all slot
   widths before mutation and checking exact reference state after transitions.
2. Preserve uninterrupted peak measurement and allocate reporting strings after
   exact post-drop baseline comparison, without subtracting reporting bytes.
3. Publish owner/growth costs, every peak/checkpoint, asymmetric probe timing and
   explicit actual-repository/API/native/WASM gates.

Validation: nine root and sixteen adapter tests, fmt/Clippy for both, root tracker
and schema checks, strict lifecycle validator and prior sparse/access validators.
Private hosted CI billing is not cleared here; no actual engine/backend adoption,
production publication, whole-browser budget or physical Android acceptance.
