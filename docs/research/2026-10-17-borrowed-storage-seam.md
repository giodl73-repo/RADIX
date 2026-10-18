# Borrowed storage seam for IceLines

Decision: prototype a small private lazy borrowed row handle in MISER; do not
replace public PlayerView or repository storage yet. EXP-005 tests this shape with
real cached realtime/TOI payloads and private ordered query projections.

## Current constraints from pinned source

IceLines 663c4f2909905c9e1d3258e26478d36355d30f4a defines public
PlayerView.stats: &SeasonStats in icelines-core/src/stats_repository.rs.
StatsRepository.season returns Option<&SeasonStats>, iter_stats yields those
references, and league/career/roster APIs yield PlayerView. Replacing the field's
type changes downstream source compatibility even if new accessors have identical
results. Sparse storage cannot provide that whole-row reference in safe Rust
without owning an assembled full row. Keeping assembled rows defeats the purpose.

The boundary extends beyond UI accessors. icelines-core/src/stats_catalog.rs uses
PlayerView for typed stat reads, sorting and domain/missing-data guards;
icelines-query/src/executor.rs accepts PlayerView and directly reads goalie_bios
and other stats fields. Existing borrowed SeasonStats APIs are deliberate public
interfaces. A convenient facade alone does not migrate these implementations.

## Candidate, implemented only in the private adapter

RowRef borrows either an inline SeasonStats or a hot row plus typed tables. Accessors
resolve a payload slot only when requested; no full SeasonStats is assembled by
query access. Full field serialization or an explicitly requested owned conversion
can resolve the complete row at the boundary. Original types and missingness stay.
Its lifetime is tied to the store, not a temporary lookup key. Ordinary Rust mutable
borrowing prevents holding a view while mutating that store; no unsafe references,
leaks, interior cache or fabricated Deref implementation are introduced.

A PlayerRef shape can combine the handle with the existing identity and optional
contract references. That shape is a measured native layout, not a functioning
replacement for every PlayerView method. Its increased handle size versus the
current view must be included in real query/UI scratch storage before adoption.

## Staged migration proposal

1. Introduce an additive read facade over current inline storage, preserving old
   APIs while testing facade accessors against every supported stat and view helper.
   Existing APIs can remain usable only while their inline owners remain.
2. Move stat catalog, query evaluator, filters/sorts and presentation entry points
   to the shared read surface. Preserve goalie qualification, season/type, traded
   last-stint guards, missing-versus-zero, contract and historical identity rules.
   Use complete existing query/golden suites, not just EXP-005 projections.
3. Design sparse updates and eviction explicitly. Replacement must release prior
   payloads; remove/swap operations must repair slots and keys, and per-window
   eviction must cascade to report stores. Do not grow append-only tables forever.
   Measure repeated refresh/eviction, peak coexistence and cache behavior.
4. Select a versioned API transition for public &SeasonStats access. A dual-store
   transition is reversible but has a measured memory cost; a per-row full clone
   cache is not accepted as free compatibility. Keep the original backend as the
   control until both semantic and complete-workload gates pass.
5. Only then wire sparse storage into actual native/WASM engine paths, verify
   source exports/revisions and all query results, measure unchanged workloads and
   apply the existing browser criterion. Retain Android as a separate device gate.

## Scope of actual rich coverage

Two local cached files contain 940 rows each, but only 917 distinct realtime IDs
and 902 distinct TOI IDs. They match 910/895 of the 933 current package skaters;
873 have both. Last-row-wins map semantics are preserved rather than inventing
aggregation or padding absent payloads. TOI carries checked season IDs; realtime
season context is supplied by the historical cache path. These inputs need not be
contemporaneous. No report contents are redistributed. Goalie bios, advanced,
saves by strength, goals-for/against and MoneyPuck are not newly covered here.

Native private query scratch can improve without an actual engine/browser gain.
EXP-004's dense memory regression remains relevant; a smaller handle does not fix
sparse-table growth capacity or settle the storage choice.

Update 2026-10-18: [EXP-006](../../evidence/EXP-006.md) now exercises private dense mutable replacement/removal/window eviction with owner/slot repair, full reference parity and bounded repeated-sweep/drop measurements. This advances the lifecycle prototype in stage 3; actual repository rosters/fetched-report LRU and consumer integration remain pending.

Update 2026-10-18: [EXP-007](../../evidence/EXP-007.md) now connects the common private lazy API to mutable owner tables. Full cached-report mutation/read parity and zero-allocation reference traversal pass; the three-backend enum grows from the earlier measured 16 to 24 native bytes. Next work moves to an additive consumer read facade and real catalog/query parity, retaining current public &SeasonStats APIs during the migration. No production storage transition is implied.

Update 2026-10-18: actual [IceLines PR #111](https://github.com/giodl73-repo/ICELINES/pull/111) implements the additive core trait and shared catalog read/sort/boolean filters with private core-owned computations. Independent pre-refactor oracle and selected native/WASM checks pass. The mutable MISER backend is not yet bound to this consumer trait; full query-executor/storage adoption remains next.

Further update 2026-10-18: [EXP-008](../../evidence/EXP-008.md) now binds the existing mutable RowRef to that actual core trait. Real catalog values, filters and full-key sort orders pass corpus/churn parity without a formula fork. The original baseline adapter remains pinned; a separate manifest identifies PR111. Full identity/contract executor, public-reference transition and production backend gates remain.

Next update 2026-10-18: [PR112](../../evidence/ICELINES-QUERY-READ.md) implements identity-aware borrowed Constraint evaluation in the actual query crate. Frozen original outcomes, independent payload reads and native/WASM checks pass. Current MISER EXP008 still pins PR111; full-query mutable replay and production ownership/surface adoption remain explicit next steps.

Further update 2026-10-18: [EXP009](../../evidence/EXP-009.md) now passes actual mutable Constraint evaluation with full window-keyed identities over all 81 corpus/churn checkpoints. All 273 constraints agree through legacy/generic/dynamic paths. Actual provider data is absent and synthetic positives are labeled separately. Next actual repository/BrowserEngine compatibility and ownership; existing &SeasonStats references cannot be fabricated from sparse tables, and a clone-cache must be counted if chosen. Native/WASM/export/revision/browser gates remain.
