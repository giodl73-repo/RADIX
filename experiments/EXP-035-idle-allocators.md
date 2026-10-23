# EXP035: allocator families across instrumented restart idle

Question: which process-local provider families decline across40s idle after
restart in BOTH full diagnostics? EXP034 measured natural private declines51.63/
37.47MiB, renderer33.30/26.25MiB and GPU9.90/3.02MiB, without tracing/dumps.
New tracing/dumps/metrics may alter reclamation; do not combine the measurements
or claim equivalent timing/causal attribution to that earlier uninstrumented study.

Two fresh original182-file EXP026 sparse-warm full75/eight/905+332/20/restart
diagnostics retain all existing nine detailed deterministic:false requests, plus
one after40s idle (ten per run). No forced collection, page action during idle,
new browser flags, product source or reduced workload. Reuse300s diagnostic-only
sampler guards/counters unchanged. Native trace input bound192MiB for this mode
only; legacy128MiB remains. Failed/unavailable dumps and every attempt retained.

Extend explicit coverage by diagnostic_restart_idle_40s. Require completed40s
idle clocks/live root, ten unique native GUID/export links and same renderer/GPU
identities for endpoint comparisons. Retain fixed provider paths even below rank
cutoffs: Blink heap/objects; PartitionAlloc array-buffer/buffer; malloc allocator/
thread-cache; main/worker V8 heap; compositor and GPU shared images. Missing paths
or byte attributes remain missing, not zero; provider/metric scopes never added.

Qualify an exact role/path/metric lifetime lead only if present at BOTH endpoints
and decreases by>=10MiB in BOTH runs, on the same PID within each run. Analyze
size, effective_size, committed_size and allocated_objects_size separately. Even
a qualified family is not an application callsite, independently owned removable
bytes or saved OS memory. Preserve increases and all missing outcomes. No rewrite
follows from a generic provider name. Preserve EXP028/030 replay bytes exactly.

Original250MiB/500ms acceptance, Android deferral and private hosted Linux remain
open. No adoption/default/Pages change or hosted retry. Six installed single-agent
role lenses and meaningful corruption/unit tests required before results commit.
