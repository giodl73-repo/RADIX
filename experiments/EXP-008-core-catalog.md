# EXP-008: actual core catalog over mutable sparse rows

Question: can the existing mutable owner-table implementation supply actual
IceLines SeasonStatsRead without changing optional values, computed catalog
results, ordering, filters or mutation semantics?

Falsification: any full-row/JSON mismatch, optional f64 bit mismatch, full-key sort
order mismatch, boolean filter mismatch, dangling removed/evicted key, or invalid
owner/slot/index relationship rejects this binding.

Consumer: PR #111 fdd9f9b9, separate pinned manifest and lock. Historical
EXP-002..007 dependencies and report validators stay pinned to 663c4f29.
Implementation reuses the same mutable store and RowRef. Core owns calculations.

Workload: pinned 75-package base corpus, eight resident windows; first eight
packages with actual partial historical realtime/TOI inputs and six mutation
states. Synthetic dense unit cases explicitly cover additional payload kinds.
Never present synthetic enrichment as observed real report coverage.

Evidence: clean lab revision, exact consumer/manifest/lock/input hashes, platform,
Rust version, profile, and per-checkpoint row/cell/order counts plus normalized
digest. Report commands cannot overwrite existing files. Run local root and both
adapter checks; review with all six local lenses. These are single-agent lenses.

Non-goals: a new allocator experiment, a speed claim, complete query executor,
repository ownership migration, native/WASM/browser memory acceptance, merge or
deployment. MISER-010 remains in progress after successful semantic binding.
