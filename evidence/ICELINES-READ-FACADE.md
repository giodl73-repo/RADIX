# Actual IceLines additive read interface

[Consumer PR #111](https://github.com/giodl73-repo/ICELINES/pull/111) implements the
additive SeasonStatsRead facade in an isolated IceLines branch. Implementation
commit fdd9f9b9cbc5bafc7d88b53536ed4a7706118d2c; production base
663c4f2909905c9e1d3258e26478d36355d30f4a. The PR is open; hosted CI was running
at publication. Nothing is merged or deployed in this pulse.

The public trait returns original-width metadata, totals/stints and all typed
optional payload references. A crate-private blanket extension keeps computations
core-owned and non-overridable by storage adapters. Actual StatId read/sort and
boolean filter entry points accept the facade; existing APIs delegate to the same
formulas. Current SeasonStats, PlayerView.stats, repository references, ownership,
marker traits, dependencies and persisted/export schemas remain unchanged.

Before production edits, clean fixture-tool commit
9af58a5dc45e456e8c3a9df2638447901504dc2b captured the original engine's observations:
108 catalog stats x 288 synthetic boundary rows, exact optional f64 bits, complete
per-stat ID order and eight boolean-filter vectors. The retained golden and producer
custody live in the consumer tests. New legacy, inline, dynamic and independently
boxed payload readers agree with that independent oracle. The split reader cannot
return &SeasonStats because it owns no assembled SeasonStats. It is a correctness
witness, not the MISER mutable backend or a memory benchmark.

Local validation passes 1,430 selected native tests/docs: 1,182 core units, four
facade integrations, two core doctests, two data, 222 query and 18 native WASM-library
tests. Core all-target Clippy, fmt, native nine-crate workspace and wasm32-unknown-
unknown WASM-crate checks pass. Full hosted CI remains a merge gate. An initial
Windows full default-debug lib-test build ran out of disk; only the new verified
task cache was cleared. Native validation then used incremental=0, dev/test debug=0,
one job, preserving failure/recovery logs and the original oracle. These build
settings do not change runtime/browser resource criteria.

MISER-010 remains in progress. The actual consumer interface now exists on a review
branch; next bind the mutable sparse reader to this core trait and run actual
catalog/query checks, then address identity/contract-aware executor, repository
roster/fetched-report eviction, native/WASM export/revision and browser resource
acceptance. EXP-004..007 remain private prototype observations. This PR alone claims
no memory or latency saving. PR #110 (stint capacity) remains a separate change.

Update 2026-10-18: PR #111 now has 29 successful checks and one skipped deployment
check at the same fdd9f9b9 head. It remains open. Hosted consumer CI is green;
merge and deployment are separate actions.
