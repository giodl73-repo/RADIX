# Actual IceLines borrowed Constraint evaluator

[Consumer PR #112](https://github.com/giodl73-repo/ICELINES/pull/112) adds PlayerRead
and Constraint::matches_read atop PR #111. Head
`43629445b8cfa349bac77bd3acf86d940933e5e8`; the PR targets the unmerged PR111 branch
to keep the query diff reviewable. Neither PR is merged or deployed by this pulse.

The new query view borrows existing identity, SeasonStatsRead and optional contract
references. Existing PlayerView evaluation delegates to the same implementation.
All existing Constraint variants use borrowed season facts: bio, season stats,
sliding windows, career aggregates, career leagues and boolean compositions.
Provider lookups retain identity IDs; historical identity references remain
specific to their caller/window. Contracts are carried without new predicates.
No private copy of catalog or query formulas is introduced.

Clean original-evaluator producer
`0a82da65028efc03f21334b4b5b3e31765431365` froze 813 constraints x 288 synthetic
cases (234,144 boolean outcomes) before production query edits. All 108 catalog
stats, six scalar comparisons/ranges, 16 bio fields, four window types, four
career aggregators, three league shapes and boolean compositions are covered.
Legacy, generic inline, independently boxed-payload and dynamic readers match.
The separate reader owns no assembled SeasonStats. This is synthetic semantic
coverage; it does not add acquired boxscore or career-history datasets.

Local checks pass 657 unique query tests/docs plus 20 data/native-WASM tests.
Targeted tests verify provider identity IDs, distinct identity objects sharing one
ID, goalie bio fallback/identity precedence/absence, empty stints, retained contract
pointers and boolean provider short-circuiting. A valid compile-fail doctest checks
borrowed-owner mutation rejection. Query all-target Clippy, fmt, native nine-crate
workspace and wasm32-unknown-unknown WASM compilation pass. Native build uses
Rust1.95.0, incremental off, dev/test debug=0 and one job. Failed new fixture/test
attempts and successful recovery are retained; original country OR semantics are
preserved. Full native UI test coverage and hosted CI remain separate gates.

Consumer evidence is under the browser-WASM wave's `miser-query-read-local.json`,
with exact original producer/fixture/executable/golden custody in query tests and
an 18-finding HART/FORGE/BENCH/PACE/KEEL/EDGE review. It is one agent applying six
lenses, with zero unresolved P1/P2. Hosted CI is required before merge.

MISER-010 remains in progress. EXP-008 already bound MISER's mutable reader to the
actual core catalog, but it still pins PR111 and has not replayed this new full
Constraint interface. Next bind that real mutable backend to PR112 and replay
identity-aware queries through refresh/removal/eviction using window-specific
identities; preserve EXP008's dependency/report provenance. Then address the public
&SeasonStats transition, actual repository rosters/fetched-report eviction and
complete native/WASM source-export/revision/browser acceptance. No new memory or
speed saving is established, and the 250 MiB whole-browser target is unchanged.

Update 2026-10-18: [EXP009](EXP-009.md) now binds the actual mutable backend to
PR112 and passes all 81 identity-aware corpus/churn states. PR112's hosted build
passes, deployment is skipped, and the PR remains open. Production repository/
BrowserEngine/native-WASM/browser adoption is still separate.
