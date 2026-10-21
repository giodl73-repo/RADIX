---
skill: roles-check
topic: native-owner-components
date: 2026-10-20
roles_used: [layout, measure, safety, consumer, teach, keeper]
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# EXP023 source/protocol review

Single-agent six-lens review, not independent reviewers. All roles selected for
component layout, allocator scope, destructive diagnostics and adoption boundaries.

|Lens|Finding|Severity|Remedy|
|---|---|---|---|
|layout|Inline headers survive component release|P2 resolved|Exact ring-capacity*sizeof(cell)+revision capacity envelope|
|layout|Source/repository sharing could make order matter|P2 resolved|Reversed orders must agree exactly|
|layout|Inactive/active components differ|P3|Measure four components separately|
|measure|Empty default repository allocates LRU|P2 resolved|In-place owning-container release; assert zero calls/requested|
|measure|Semantic/input allocations contaminate owner bytes|P2 resolved|Separate engine before fixed baseline and no formatting during release|
|measure|Requested heap is not browser memory|P3|No RSS/WASM/250MiB adoption inference|
|safety|Destructive engine cannot serve users|P2 resolved|Isolated source copy only; no production methods or consumer edits|
|safety|Allocator changes introduce risk|P3|Reuse existing System forwarding module unchanged|
|safety|Overflow/double-counting can fake split|P2 resolved|Checked sums, envelope, zero post-drop and analyzer corruption tests|
|consumer|Compaction might lose source/export data|P3|No compaction yet; full pre-release detail/export/query fingerprints|
|consumer|Cold rebuild affects reselect latency/rollback|P3|Separate future prototype gates; no claim from split|
|consumer|Native source matches actual consumer|P3|Tracked clean source plus appended methods/bin only; hashes pinned|
|teach|Destructive freed bytes are not realized savings|P2 resolved|Explicit diagnostic-only conclusion and prototype lead threshold|
|teach|One order/process insufficient|P3|Three repetitions/two orders/default+sparse, all exact checks|
|teach|Corpus must be pinned independently|P3|Restored catalog SHA plus each payload hash/size verified|
|keeper|Source before representative runs|P3|Clean committed producer and binary/source provenance|
|keeper|Failed preflight must survive|P3|Preserve missing-design-schema build log; fresh corrected snapshot|
|keeper|Open resource/mobile/hosted gates remain|P3|No default/merge/publication/hosted retry; MISER-011 in progress|

Roles6; P1:0; P2:7 resolved; P3:11. APPROVED-WITH-CONDITIONS for measurement.
Top finding: component deallocation does not implement or prove an optimization.
Consensus layout/measure/safety requires allocation-free releases with exact
order-independent conservation. Amendments: (1) four components plus exact remaining
envelope; (2) in-place zero-allocation releases and unchanged allocator; (3) isolated
append-only source hooks with pre-release full semantics.52 lab tests/strictClippy
pass. 12 fresh processes/24 scopes, both release orders and3 repetitions agree exactly on components and full pre-release semantics. Both native strictClippy pass;9 actual-report and4 producer negatives reject corruptions;1277-file source audit and52 archive custody checks pass. Inactive repositories meet20% lead in both states/backends. MISER-012 prototypes next; no implemented saving or adoption. Original browser/mobile/private-hosted gates remain open.
