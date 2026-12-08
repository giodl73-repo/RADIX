# EXP015: allocator-provider diagnostics

Question: can detailed Chromium dumps expose allocator-provider data for the shared
app renderer, with direct phase/GUID/PID correspondence in two fresh runs? The data-
sufficiency hypothesis fails if a requested dump, app PID, provider units or identity
link is missing. Allocation dominance remains unproven unless scopes/ownership
support a comparison. Do not add allocator parents/children or overlapping ownership
roots, or equate reported allocator bytes with OS private bytes.

Extend the unchanged EXP014 diagnostic with memory-infra tracing and five explicit
requests: blank, offline-ready,40s idle, first season/detail, engine restarted.
Every request uses deterministic:false and detailed level; no forced GC is requested.
Keep original launch,1280x800, service-worker policy, artifact023138e8 and Windows
sampler. Two fresh processes, all seven stages/eight samples each. Preserve exact
responses, dump GUIDs, allocator attributes/units/ownership edges, source, identities,
raw traces and failures. Natural collection and dump instrumentation may affect data.

This is not a normal75-package workload or a250MiB acceptance test. EXP013 failures
remain authoritative. No product/default-backend change, launch switch, baseline
subtraction, service-worker blocking or new worker debugger. Record missing/ambiguous
metrics instead of forcing a ranking. The default probe also fixes snapshot end-time
bounds, marks cleanup events separately and clears its completed trace timeout;
old EXP014 bytes/limitations remain intact. Routine all-target Rust guards must pass.

Primary protocol: installed pinned Playwright protocol.d.ts documents deterministic
memory-dump mode as forcing GC; use false explicitly. Official schema reference:
https://github.com/ChromeDevTools/devtools-protocol/blob/master/json/browser_protocol.json
