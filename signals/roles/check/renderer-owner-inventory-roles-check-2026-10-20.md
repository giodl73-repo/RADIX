---
skill: roles-check
topic: renderer-owner-inventory
date: 2026-10-20
roles_used: [layout, measure, safety, consumer, teach, keeper]
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# EXP022 source/protocol review

Single-agent six-lens review, not independent reviewers. Selected all six for
ownership representation, instrumentation, semantic and custody boundaries.
Artifacts: EXP022, module-owners.mjs, renderer-owners.mjs, renderer_owners.rs.

| Lens | Finding | Severity | Remedy |
|---|---|---|---|
| layout | Active/resident/recovery can alias buffers | P2 resolved | Identity-based unique backing map and length conservation |
| layout | Viewport/results may alias rows | P3 | Read strict reference alias; do not count as two result allocations |
| layout | WASM capacity is not requested Rust retention | P3 | Separate metric; no owner/heap/OS summation |
| measure | Debugger/heap/retry changes timing | P2 resolved | Explicit all-run diagnostic, no normal substitution |
| measure | Heap counters may overlap external/WASM storage | P2 resolved | Preserve raw fields separately; no residual allocator inference |
| measure | Checkpoint spans are not peaks | P3 | Keep raw original OS totals and sampling limitations |
| safety | Unexpected breakpoint can expose wrong module | P2 resolved | Source shape, function/module/hit-breakpoint validation; always resume |
| safety | Missing worker metrics must not become zero | P2 resolved | Cold unavailable; required unique initialized engine elsewhere |
| safety | Evaluating initializer could create extra WASM | P2 resolved | Source guard on cached return; only existing initialized engine target |
| consumer | Recovery bytes support unsaved export | P3 | Inventory without removing owner or changing restart semantics |
| consumer | Retry can change storage-read sequence | P3 | Disclose existing storage retry action; no normal claim |
| consumer | Query completeness must survive | P3 | Original full rows/assertions and7 checkpoint row expectations |
| teach | Small explicit owners do not prove leak-free | P3 | Inventory scope only; no unobserved transient/native-release claim |
| teach | Distinct isolates needed before comparisons | P2 resolved | Reject duplicate isolate IDs and ambiguous target identity |
| teach | Predeclare actionable ownership lead | P3 | Repeated removable10MiB without contract loss; otherwise negative |
| keeper | Preserve all raw failures/source | P3 | Fresh paths/clean source before capture and gzip/hash custody |
| keeper | Full workload/post-marker checks separate | P3 | Reuse legacy reader for structure only; its labels do not confer normality |
| keeper | Remaining gates cannot be waived | P3 |250MiB/Android/private-hosted remain open; no merge/publication |

Roles6; P1:0; P2:7 resolved; P3:11. APPROVED-WITH-CONDITIONS for collection.
Top finding: overlapping heap/capacity/explicit owner metrics cannot be summed into
whole-browser cost. Consensus layout/measure/teach requires alias-aware accounting
and distinct metrics. Amendments: (1) unique backing identity/length checks;
(2) explicit diagnostic timing/retry scope and unchanged application;
(3) validated module frame/unique isolate/cached-init guards with guaranteed resume.
46 local Rust tests, formatting, strictClippy and checker pass. Two full captures/7 checkpoints agree exactly on explicit owners and WASM capacity; all metrics available. Eight actual-capture mutations, full source/input/marker and raw-maximum checks pass. Named buffers do not meet10MiB lead; no rewrite selected. Separate V8/embedder/backing/capacity/OS metrics do not imply additive costs. Approve evidence only; native source/repository split is next and original gates stay open.

28 exact gzip archives retain both compressed/expanded custody hashes. Original source remains unchanged; no optimization/adoption or budget pass is claimed.
