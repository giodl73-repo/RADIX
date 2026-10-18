# Pulse 12: actual catalog binding for mutable sparse ownership

Scope: EXP-008 binds the existing RowRef directly to SeasonStatsRead from
IceLines PR #111. A separate pinned manifest and lock preserve all historical
baseline dependencies and validators. Domain computations remain in IceLines.

Acceptance: actual 108-stat optional bit parity, complete stable full-key sort
orders, boolean filter parity, typed row/JSON parity, owner/slot/index validation,
75 base packages with eight resident windows and six actual cached-report mutation
states. Dense synthetic payload refresh/removal tests remain separately labeled.

Validation and final evidence are recorded in evidence/EXP-008.md when complete.
MISER-010 remains in progress: full identity/contract executor, production
repository ownership/rosters/report eviction, native/WASM/export/revision and
browser/device resource gates remain. No changed browser budget or merge/deploy.
