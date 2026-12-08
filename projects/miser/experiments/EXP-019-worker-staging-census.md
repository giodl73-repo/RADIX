# EXP019: worker staging-buffer census

Question: do completed worker load-input buffers accumulate to a10MiB-scale cohort
through the full75 workload, making an ownership-handoff experiment worth its cost?
A persistent cohort hypothesis is refuted if older inputs become unobservable;
WeakRefs cannot prove strong reachability/leaks even when still observable.
Select further staging investigation only if at least10MiB of input buffers remain
observable after75 in BOTH fresh runs. The first8 canonical inputs total only
5.2043MiB; deleting a staging copy alone does not imply a10MiB process saving.

Two fresh restored9bae39fd sparse artifacts, original Chromium153 launch/viewport/
service-worker policy/Windows sampler and original75/eight/905-and332/20/restart
acquisition actions. Diagnostic EXCEPTION: explicitly restart an empty engine before
package1, install a message listener using Playwright Worker.evaluate, and weakly
observe every operation:load ArrayBuffer. This changes worker startup/lifecycle and
timing; it is NOT a normal memory control. No new application code or protocol,
forcedGC, tracing/dumps, UI hiding or service-worker blocking. Keep startup/priming
samples; measure ALL instrumented phases rather than discarding the extra stage.

Observe request ID/generation/initial byte length and weak buffer only, max1000
records, reject drops. Snapshot observer-ready,after1/8/9/75,each import,queries and
old worker termination at final restart. Read each WeakRef once per snapshot; this
can keep it through that evaluation job. No payload/views/bytes stored strongly.
77 loads expected:75 catalog inputs plus2 canonical archive packages. Final old
worker is terminated, so its metrics are unavailable (not a fabricated zero).
Preserve exact source hashes/main staging-copy guard, records, OS samples and all
failed attempts. Rust independently validates catalog per-input sizes/order and
request identities, counters, residency, imports/query count and nine checkpoints.

The client tests explicitly retain borrowed input/backup semantics. Main raw bytes
serve exact exports and last-good recovery; Rust validates/builds before eviction.
Do not remove these contracts on the strength of a byte-count hypothesis. Any
candidate needs new explicit ownership semantics, full failure/cancellation/recovery
checks and normal ABBA evidence, independently of this diagnostic.250MiB remains
failed; Android is user-deferred and private hosted Linux separately unverified.
