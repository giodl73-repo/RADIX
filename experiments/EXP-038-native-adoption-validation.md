# EXP038: finish native boxed-storage validation

Consumer: clean ICELINES PR116 commit
`4d5764244dd7a2239a2496961397e715cf10a50c`. Native only; no browser work,
default change, merge, network fetch, allocator rewrite or consumer source patch.

Question: do the actual native loader and career fan-out retain less memory with
`boxed-stats`, without a repeatable query-latency regression? EXP037's per-season
BrowserEngine layout alone cannot answer this question.

Build an external lab binary against the pinned consumer with its locked package
versions. Same optimized release profile and allocator forwarding in both builds;
separate target directories, distinct executable hashes, compiled feature labels.
`send-sync` is enabled in both to check server-compatible storage (its zero-size
marker choice does not change row storage). No consumer source is modified.

Three fixed workloads, four fresh processes each, A B B A:

1. `active`: `load_into_repo(20252026, Regular, default_snapshot_store)`, as used
   by native CLI and server startup.
2. `active-careers`: the same plus production career fan-out for player IDs
   8478402, 8471675 and 8471214.
3. `career-cohort`: fresh capacity-80 repository, production career fan-out for
   the 20 active-season skaters with highest GP (player-ID ties). This is a
   reproducible selected cohort of real data, not a claim about every CLI cohort.

Hash every bundled and snapshot input before and after captures. Default snapshot
paths are read only; do not redirect HOME/USERPROFILE. Source inputs remain local.
Full identities, stats, contracts, roster memberships and all resident-window query
results must agree across variants. Stable complete serialization precedes timing.
Six parsed stat/bio/boolean filters and catalog sorts use the production repository,
query evaluator and stat catalog; this is shared native query work, not HTTP/HTML
end-to-end latency. No provider-dependent/sliding/network queries are included.

After construction, capture requested retained/peak bytes, allocation calls and
elapsed time. Two external process snapshots (before construction / after load)
record Windows private bytes and RSS. These include allocator/runtime/page costs;
their difference is not an exact allocator-metadata attribution. All observations
and query output allocations are outside the requested construction scope.

For oldest/middle/newest resident windows, run six queries, five warmups each,
then 21 batches of 16 executions each. Retain every batch's per-operation ns.
Report per-query median and observed p95, and both reversed process-pair ratios.
An observed >10% median or p95 increase in BOTH pairs for any query is a repeatable
regression screen failure. A single-pair increase is inconclusive, not erased by
averaging. These small-sample screens are not universal speed guarantees.

No global-default recommendation unless all three workloads reduce requested
retention, process-private-byte evidence is favorable, full parity passes, and
both pairs meet the latency screen. A failed/inconclusive screen is a completed
validation outcome and keeps the native default unchanged. Retain all failures;
one bounded capture pass, no preferred retries or new observer campaign.

Validate source with strict Clippy and meaningful harness checks. Existing PR116
core/lifecycle/engine tests cover rich-row mutation and WASM/send-sync compatibility;
read back hosted CI state separately. Preserve source, lock, binary, inputs and raw
reports with hashes; review all six MISER lenses and update MISER015 and PR116.
