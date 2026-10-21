# EXP029: current viewport draw/layout linkage

Hypothesis: updating ViewportTable.draw calls synchronously trigger layout in the
current retained EXP026 sparse-warm artifact. Test two fresh full75/eight-resident/
905+332-import/20-query/restart diagnostics, no candidate rewrite yet. Wrap the
existing module prototype and geometry method without changing application bytes;
mark each draw and retain phase, input/result range, geometry calls and exceptions.
Trace native Layout events and blink.user_timing draw boundaries. Record cumulative
browser layout/style metrics at checkpoints, plus nine detailed allocator dumps.

A synchronous-layout lead qualifies for a separately specified targeted trial if
at least50% of updating draws contain a complete same-PID/thread Layout event in
both runs, with at least one such draw in first8 packages and warm queries in each.
Updating means a TABLE geometry read in the original draw; cheap early returns
are reported separately. Native event boundaries, not subtraction of unrelated
page/native clocks, establish containment. Missing/ambiguous boundaries, events
crossing draw edges, unsupported Layout event formats and incomplete traces are
explicit failures/partial observations, never silently counted as contained.

Interpretation: contained synchronous layout links draw to layout work, not a
particular Blink object's allocation stack, available memory saving or leak.
Reinspect current allocator/type evidence separately. This new mechanism screen
does not lower EXP028's10MiB stable-path screen or explain the historical529ms query.
If screen fails, reject this synchronous-draw lead and do not trial a rewrite on
its basis. Preserve all failed dump responses, raw data and negative outcomes.

Instrumentation changes timing and liveness. Per-phase evaluation/metrics, native
tracing, prototype/method wrappers and detailed dumps are not normal controls.
Extend only diagnostic sampler duration180s→300s in a separate generated copy;
all original OS counters/discovery and normal producer remain untouched. Keep
original250MiB/500ms, normal launch/viewport/data and Android deferral. No normal
performance/saving/adoption/phone/private-hosted/publication claim. Commit producer
before captures, retain exact asset/generated-source hashes and review six lenses.
