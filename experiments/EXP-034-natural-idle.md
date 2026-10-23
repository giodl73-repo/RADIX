# EXP034: natural idle after engine restart

Question: does process private memory naturally decline by10MiB after40s idle in
BOTH complete runs, without GC/purge/page actions? EXP033 baseline workbench PID
group remains about72-74MiB above startup at engine-restarted. Those are process
observations, not a retained app allocation, removable bytes or leak diagnosis.

Run two fresh original EXP026 sparse-warm182-file artifacts, unchanged engine/data/
UI/launch/viewport/full75/eight/905+332/20/restart. Derivative producer reverses
exactly to normal-post-binding apart from an absolute module path and one tail
invocation AFTER the normal sampler terminates and original counters freeze.
Capture idle samples separately with a new instance of the unchanged Windows
sampler and the SAME still-live owned browser root. No extra CDP/trace/GC before
or during tail. Existing process binding runs only after both samplers stop.

Keep all original82-phase prefix counters and250MiB/500ms results unchanged.
Rust composes existing normal_processes qualification with tail boundary checks,
unique rooted PID samples/checked byte sums/monotonic elapsed and >=40s coverage.
Compare last five engine-restarted prefix samples with last five tail samples
after35s, using medians separately for private and summed working set. Both runs
need >=10MiB private decrease for the declared natural-reclamation lead; otherwise
reject that hypothesis for this40s window. Preserve min/max/raw samples too.
Do not subtract idle results from original peaks, drop unknown PIDs or call idle
an optimization. Delayed role probes cannot name transient historical ownership.

No rewrites, acceptance waiver, new flags, forced collection, product adoption,
phone/private hosted retry or public release. Preserve all attempts/source hashes,
failed/corrupted inputs and six installed single-agent review lenses.
