# Pulse 12: actual catalog binding for mutable sparse ownership

Scope: EXP-008 binds the existing RowRef directly to SeasonStatsRead from
IceLines PR #111. A separate pinned manifest and lock preserve all historical
baseline dependencies and validators. Domain computations remain in IceLines.

Acceptance: actual 108-stat optional bit parity, complete stable full-key sort
orders, boolean filter parity, typed row/JSON parity, owner/slot/index validation,
75 base packages with eight resident windows and six actual cached-report mutation
states. Dense synthetic payload refresh/removal tests remain separately labeled.

Validation passes 48 local tests, root/both adapter Clippy/fmt and schema checks.
Clean-revision replay passes 81 checkpoints, all 108 catalog stats, 756 complete
sort orders and eight filters. Evidence is recorded in evidence/EXP-008.md.
MISER-010 remains in progress: full identity/contract executor, production
repository ownership/rosters/report eviction, native/WASM/export/revision and
browser/device resource gates remain. No changed browser budget or merge/deploy.
