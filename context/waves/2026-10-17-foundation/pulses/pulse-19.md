# Pulse19: startup attribution

EXP014 completes two fresh seven-stage tracing diagnostics. Direct frame/worker
markers put page, service worker and engine workers in one app renderer; a distinct
service-worker-process hypothesis is refuted. Another renderer hosts Chrome's
omnibox UI before app loading; unassigned renderer bytes stay unassigned.
No engine worker exists before first data load. Attached service worker remains
running through40s idle; no causal attachment/lifetime claim. Rust streaming trace
analysis and three guards pass; all-target tests include them. No product change
or normal memory pass. MISER-011 remains in progress; allocator-level attribution
is next, Android deferred, private Linux billing still blocked.
