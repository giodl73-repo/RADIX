---
topic: boxed-native-stats
date: 2026-10-22
roles_used: [layout, measure, safety, consumer, teach, keeper]
p1_count: 0
verdict: QUALIFIED-NATIVE-PROTOTYPE-ONLY
---

# Boxed native stats review

Six single-agent lenses, no delegation/independent-reviewer claim. Reviewed final
four-cfg source diff/hash maps, distinct binaries/isolated caches, both full suites,
four raw actual-engine ABBA reports, complete semantic fingerprints, byte/peak/call/
timing tradeoffs, negative identical-bin guard and retained invalid/failed setup.

|Lens|Finding / disposition|Severity|
|---|---|---|
|layout|Net native retention21.34%/10.58% lower, peaks24.09%/23.61% lower; boxed allocations included, no row/field narrowing|P3|
|measure|Memory figures repeat exactly in both pairs; full75 ends with8 residents. Debug two-run timing ratios0.917–1.004 are exploratory|P3|
|safety|Both variants1183+18 tests/Clippy pass; full resident queries/details/exports/metadata match, components conserve/drop returns0|P3|
|safety|Shared-cache identical B rejected before captures; separate caches/distinct binaries and final negative guard verified|P3|
|consumer|Actual native default engine only; WASM already boxes, so no new WASM/browser/250MiB/phone/default claim|P3|
|teach|Large inline map values can cost spare capacity; extra6304/48674 allocations, query indirection/allocator metadata remain tradeoffs|P3|
|keeper|Original setup budget exceeded; failures/invalid B retained, exactly one actual ABBA pass. Close trial, do not extend diagnostics|P3|

P1:0/P2:0 for native evidence; P3:7. Qualify a native adoption review only. Full
production/query/rich-report/feature/platform adoption gates are NOT complete.
Browser investigation remains parked and resource target remains unmet.
