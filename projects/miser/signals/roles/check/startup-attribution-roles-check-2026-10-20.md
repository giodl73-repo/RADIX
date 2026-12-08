---
skill: roles-check
topic: startup-attribution
date: 2026-10-20
roles_used: [layout, measure, safety, consumer, teach, keeper]
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---
# Startup diagnostic and Rust analysis review

Single-agent lenses. Scope: diagnostic attribution/tool correctness, not browser
release approval. Reviewed probe9d9acef, both raw reports/traces/OS samples/target
and version events, actual frame/worker markers, Rust streaming example and tests,
framework source provenance, unchanged artifact023138e8 and normal EXP013 gates.

| Role | Finding | Severity/disposition | Evidence/remedy |
|---|---|---|---|
| layout | Aggregate renderer bytes do not isolate worker allocations | P2 resolved | Shared process explicitly includes page/SW/engine; no thread-cost claim |
| layout | Streamed trace avoids retaining unrelated event arrays | P3 verified |31,169/30,905 events reduced to selected markers/maps; no byte claim |
| layout | Report/sample input files still use bounded owned parsing | P3 explicit | Size caps, typed selected fields; no constant-space or zero-allocation claim |
| measure | Tracing adds a service process and other overhead | P2 resolved | Diagnostic only; no250MiB acceptance or subtraction |
| measure | Worker PID must link to both frame and captured target | P2 resolved | CommitLoad/worker IDs/URLs plus sampled renderer-role checks |
| measure | Nonatomic queries/cleanup events could misstate lifetimes | P3 bounded | Snapshot timing limits documented; idle inference uses captured snapshots/version updates |
| safety | Unknown/ambiguous identities must not silently map to page | P3 verified | Missing target/URL, ambiguous frame and renderer checks reject |
| safety | Duplicate PIDs and backwards clocks can corrupt sums | P3 verified | Selected-sample uniqueness and strict increasing elapsed time |
| safety | Probe must not change worker/engine behavior | P3 verified | No new worker-session attachment, no GC/block/hide/launch changes; load/detail/restart pass |
| consumer | Startup is not the complete workload | P2 resolved | EXP013 normal82-phase failures remain authoritative |
| consumer | Distinct service-worker process claim is false here | P3 verified | Two fresh direct mappings share app PID; no product optimization selected |
| consumer | Chrome UI remains part of whole-browser accounting | P3 explicit | Direct chrome:// frame attribution, unassigned renderers retained, no exclusion |
| teach | Observed attached/running40s is not a causal debugger claim | P3 explicit | Pinned framework auto-attachment observed; no detach counterfactual |
| teach | Analyzer memory property needs a precise boundary | P3 explicit | Streams trace; retains selected markers plus bounded reports/samples; no measured analyzer gain |
| teach | A missing startup engine narrows the next investigation | P3 bounded | No pre-load worker in both runs; allocator-level app-renderer attribution next |
| keeper | All raw/source inputs must be recoverable | P3 verified |13 exact gzip archives, framework/protocol hashes and source IDs |
| keeper | Example tests must run in routine validation | P2 resolved | Default local/CI commands strengthened to all-targets;12 local tests pass |
| keeper | Hosted private tests remain unverified | P3 retained | Billing blocker unchanged; no retry loop or new CI-success claim |

Three amendments: separate direct process mapping from causal allocation/lifetime
claims; preserve diagnostic overhead/unassigned processes and all original budget
boundaries; wire Rust example guards into routine tests and retain source custody.
All five P2 findings resolved for diagnostic/report scope. Full250MiB/mobile/hosted-
private acceptance remains open. No application change or deployment.
