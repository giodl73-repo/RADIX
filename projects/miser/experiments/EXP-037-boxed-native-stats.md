# EXP037: native inline versus boxed SeasonStats map values

Hypothesis: shrinking native HashMap values from SeasonStats to Box<SeasonStats>
saves at least10% whole-engine requested retention in BOTH first-eight and all75
states in BOTH reversed ABBA pairs, without increasing construction peak.
A negative pair or any complete semantic mismatch rejects this candidate screen.
The extra per-row allocation/pointer indirection and construction time are costs.
Do not infer native wins from existing wasm32 boxing or size_of alone.

Pin clean consumer393304d72518453a25371c4675356ceb3bee6dee and unchanged75-package
corpus catalog77114344188704af8d1752feffdb0d8ae10ab01234869f1e12903f0a5cfbb206.
Create two exact tracked-source snapshots with the existing EXP023 append-only
release hooks/native probe. A keeps native values inline; B switches ONLY the four
existing StoredSeasonStats/store_stats cfg attributes so native follows the
existing boxed path. No sparse-storage feature, stat narrowing, capacity clone,
source release, query/index/normalizer change, new unsafe or consumer worktree edit.
Same original Cargo.lock/toolchain/build profile and unchanged allocator forwarding.
The small probe derivative adds construction Instant duration and correct037 scope.

Run four fresh processes A B B A after all builds/tests, quiet and sequential.
Same authenticated input buffers and semantic preflight are outside measured scopes.
Actual BrowserEngine loads first8/full75; stages replacements with original8 limit.
For each state, preflight selects ALL8 residents and hashes20 full query results,
all referenced player details, full package exports/metadata and resident revisions.
Require complete digests/counts equality across all four runs, including goalie/
filter/sort cases. Instrumented destructive release happens only AFTER retained/
construction measurements; all released components plus envelope must conserve
owner bytes and final drop return to baseline. No user-facing destructive path.

Measure requested retained/peak/cumulative bytes/calls and construction Instant ns.
Report all samples and both reversed pairs; native allocations are not RSS/WASM/
browser or mobile acceptance. Timings are exploratory with only two runs/variant,
not a speed claim. >2x construction time in BOTH pairs is a stop/follow-up condition,
not something to hide behind a memory win. No construction overlaps captures.

One candidate, at most one correctness/source correction, one fixed measurement
pass. Preserve failures and stop rather than extending into attribution. A win
qualifies only an adoption proposal; actual native rich reports/mutation coverage,
query performance and production migration remain separate gates.250MiB stays unmet.

Pre-measurement build integrity amendment: use distinct A/B Cargo target caches
and require different executable hashes. First resumed shared-cache B checks were
invalid (same binary as A), detected before any measurement. Preserve them; do not
count as boxed correctness coverage. This changes build isolation, not candidate,
workload, thresholds or measured allocation instrumentation.
