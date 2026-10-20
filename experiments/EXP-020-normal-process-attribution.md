# EXP020: normal-prefix process costs with post-measurement markers

Hypothesis: late page/worker/browser-UI performance markers and process birth/type
metadata can attribute costs in two original full normal workload captures, without
creating an attribution session, trace or evaluating extra JS during measurement.
Falsify data sufficiency if page/engine markers are missing/ambiguous, samples keep
arriving after attribution starts, prefix coverage changes, trace loses data or
required identity/time guards fail. Optional browser-UI/SW failures remain unknown.

Two fresh restored9bae39fd sparse artifacts, original Chromium153/1280x800/allowedSW/
Windows100ms requested,500ms discovery sampler and75/eight/905-and332/20/restart
normal actions. Copy unchanged producer actions and assertions. Retain all82 phases,
full original250MiB totals and500ms warm gate. No GC/dumps/trace/session/evaluation
added before the normal sampler exits0. Record sample count/monotonic boundary.

ONLY THEN start browser CDP, type/target queries and blink.user_timing tracing.
Inject unique performance.mark into the owned page/final engine/existing SW and
isolated browser_ui targets, recording returned URL/target identity/trace PID.
Legacy target attach/evaluation/detach occurs exclusively after sampling. Preserve
unknown/failed optional targets, all post trace events and loss records. Final engine
identity cannot retroactively identify a terminated old worker; keep such PIDs unknown.

Query owned live process creation UTC milliseconds after stop. For each sample,
qualify a late role only if live birth is no later than root birth plus PREVIOUS
sample elapsed, with1s conservative margin. Sampler starts after root creation;
previous output precedes current counter reads. This intentionally underclassifies
and rejects later PID reuse; first sample has no historical role qualification.
Check root/type consistency, positive unique PIDs and stable endpoint wall/monotonic
clock drift <=100ms. Unobserved clock jumps are not independently attested. Do not
claim strong historical process identity absent these qualified bounds.

Streaming Rust parser independently validates unique performance tokens/PIDs/types,
counts/coverage/input order, boundary ordering, creation bounds and byte accounting.
Annotate every sample by known app renderer, mapped browser-UI renderers, browser/
GPU/services and unclassified. Every PID remains in total. Roles are process labels,
not per-thread allocations, independent app cost, causal resource ownership, physical
RAM or a budget subtraction. Later tracing process bytes never enter the prefix;
existing unknown bytes are never dropped. Component peaks need not be concurrent;
report the breakdown at the actual complete-group maximum plus selected normal phases.

Preflight smoke only confirmed marker capability, no sampler/workload acceptance.
No application/default/protocol/publication change. Android remains user-deferred;
private hosted Linux independently unverified. Original250MiB stays unchanged.
