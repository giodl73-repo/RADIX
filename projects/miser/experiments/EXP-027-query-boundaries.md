# EXP027: diagnostic query timing boundaries

Question: does worker request-to-reply time dominate the completed query interval,
or does most observed time sit outside that boundary? Predeclare dominance as
worker roundtrip >=50% of Node total for at least16/20 queries in both fresh runs.
If not met, reject a worker-dominant lead for these diagnostics; this does not
exclude occasional worker stalls or attribute the historical529.244ms sample.

Run two sequential fresh sparse-warm browsers, exact EXP026 retained artifact,
original75 packages/eight residents/905+332 imports/20 queries/restart. Reuse the
pinned normal producer with assert-counted modifications, no source/data/WASM edits.
Install diagnostic main-thread submit capture, Worker interception and DOM mutation
observer. Record Node click/assert durations and browser submit/post/reply/commit
stamps with request IDs, rows and errors. Worker interval includes scheduling,
engine, serialization and transport; it is not Rust execution time. Mutation
commit is observable DOM completion, not a paint guarantee. Extra evaluations
between queries and hooks change timing: none are normal controls or acceptance.

Rust analysis rejects incomplete queries, duplicate/mismatched IDs, reply errors,
wrong rows, nonfinite/negative/unordered stamps, missing full workload, altered
latency totals or cross-run artifact/archive/runtime drift. Keep raw captures,
generated producer, provenance and negative outcomes. Do not compare unrelated
clock origins. Report durations and outside-submit-to-commit residual separately;
no baseline/process subtraction, changed gates, performance fix, default adoption,
phone execution or private hosted retry. Original250MiB/500ms failures remain.
