# EXP016: full-workload allocator lifetimes

Question: does compositor-provider attribution continue growing across the full
75-package workload, or plateau independently of loaded/resident season count?
Refute monotonic-growth speculation if checkpoints fall or plateau in either fresh
run. This is descriptive attribution, not a leak test or a causal CSS experiment.

Two fresh original-launch Chromium153 processes use the verified restored sparse
artifact023138e8, 1280x800, service workers allowed, unchanged Windows sampler and
official data-20242025.tar.gz. Preserve the normal 75 ordered packages, eight-season
resident ceiling, both 905/332 imports,20 warm queries and restart. Copy workload
actions/assertions from consumer memory.mjs, retaining source hash. No product edits,
GC requests, launch switches, service-worker blocking, UI hiding or new worker debugger.

Instrumented checkpoints: blank,catalog-ready,offline-ready,after8,after9,after75,
regular import,playoff import,queries settled,restart. Nine detailed deterministic:false
dumps (all except catalog). At least eight OS samples per checkpoint and the original
two per package. Keep startup idle15/40 and player-detail action out of this full mode;
they were EXP015-only diagnostic actions, not the normal workload. Additional snapshot
waits/dumps/tracing alter timing and memory; no normal250MiB acceptance inference.
Sampler180s limit stays unchanged; archive failures/incomplete runs rather than retrying
an expired observation handle. Fresh output paths only. Preserve complete traces,
provider ownership graphs, requested GUID/native spans/exported IDs, phase clocks,
identities, OS samples, DOM/scroll height and source. Require no trace loss, full workload
counts, direct frame/worker/PID linkage and required provider byte metrics. Report each
root separately, never sum overlapping roots/children or equate them with OSprivate.

Extend Rust's bounded streaming reader with explicit full75 coverage, exact expected
checkpoint order and workload-count validation. Keep legacy EXP014/015 results identical.
Full75 traces may exceed old128MiB cap: retain a documented bounded cap only if actual
captures require it. Tests must reject missing/swapped coverage and incomplete workload.
Next optimization is chosen from repeated evidence, not a favorable lone checkpoint.

## Revision B after two preserved failed captures

Initial runs exp016-full-1 and-2 both stop at after8 with success:false; no trace
loss. Each trace has an unfinished ProcessMemoryDump in a chrome.mojom.UtilWin
process. This is observed correspondence, not proof of the underlying cause.
The original nine-successful-dumps criterion is NOT met. Do not delete or relabel
these captures, accept partial app records from those failed globals, or weaken
strict validation.

For fresh follow-up full-3/full-4 only, --retain-failed-dumps lets workload actions
finish after an unavailable dump. Record every response, with no same-phase retry.
Strict Rust validation still rejects any failed request. Explicit optional
--allow-incomplete-dumps yields a descriptive report with data_sufficient:false,
failed phases marked provider_values_unavailable:true and NO provider values there.
Only successful requests get phase/GUID/PID-validated attributes. This cannot prove
the original data-sufficiency hypothesis or resource acceptance; report its failure.


## Export-shape amendment

Run4 successfully exports one process-local allocator block plus a distinct block
whose every allocator name is global or global/*. The old exactly-one-block guard
rejects this shape. Keep exactly one process-local block and one totals block per
native span/PID/export ID; retain supplemental global-only blocks separately in the
full-mode result. Never merge their roots into the process accounting or add them.
A negative guard still rejects duplicate process-local blocks. This is a validated
schema distinction, not permission to accept arbitrary split/missing records.
