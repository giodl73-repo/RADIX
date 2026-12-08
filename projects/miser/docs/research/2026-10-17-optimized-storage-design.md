# First optimized storage experiments

Decision basis: [real baseline](../../evidence/EXP-002.md), not EXP-001's synthetic
percentage. These are proposed candidates, not implemented consumer changes.

## First: right-size finalized stint vectors (EXP-003)

Keep `SeasonStats.team_stints: Vec<TeamStint>` and its public API. At finalization,
try shrinking its spare capacity after the builder has sorted/validated all stints.
Compare direct normalization with and without the step. Do not clone baseline rows
before measuring: Vec::clone may already remove spare capacity and erase the cost
we intend to measure. Retain empty, single, multi-stint and traded-goalie cases.

Reason: first-eight capacity exceeds used element space by 1,914,192 native bytes.
This is a simpler experiment than changing all report accessors. Shrinking may add
one realloc per row and may regress load time; allocator-requested reduction need
not lower RSS or WASM linear-memory high-water marks. Measure retained, construction
and conversion peaks, total calls, and native/WASM load/query/export parity before
adoption. If the tradeoff fails, retain the rejection and try direct exact-capacity
construction. Do not move string data or change stint ordering to manufacture a win.

## Second: typed hot rows and sparse report stores (EXP-004)

Prototype a private store separate from the current repository:

```rust
struct HotSeasonRow {
    // Preserve current scalar widths and all missing bits.
    key: SeasonRowKey,
    totals: StatTotals,
    team_stints: Vec<TeamStint>,
    reports: ReportSlots,
}
struct ReportSlots {
    realtime: Option<NonZeroU32>,
    advanced: Option<NonZeroU32>,
    goalie: Option<NonZeroU32>,
    time_on_ice: Option<NonZeroU32>,
    goals_for_against: Option<NonZeroU32>,
    goalie_advanced: Option<NonZeroU32>,
    goalie_saves_by_strength: Option<NonZeroU32>,
    goalie_bios: Option<NonZeroU32>,
}
// Each slot indexes a separately owned Vec of the corresponding existing type.
// Private constructors validate index bounds; no unsafe packing or narrowing.
```

The current 660 bytes of inline optional fields motivate this candidate; neither
its final Rust layout nor its net saving is established. Retain full original
payload types and values. First compare equivalent row stores, including keys,
lookup index/capacity, table overhead, sparse/dense/rich reports and conversion
coexistence. Do not compare Vec rows with a full indexed repository as if they
provide the same functionality.

Borrowed `PlayerView` currently exposes `&SeasonStats`. Sparse storage cannot
pretend to return that reference without materialization or an API change. Design
an accessor/view seam and measure query overhead before adoption; never leak
reconstructed rows or introduce a per-query full-row clone cache. Row-level equality,
missing-versus-zero, goalie rules, historical stints, native/WASM serialization and
revision/export behavior are mandatory gates.

Defer flattening stints, per-window key elimination, fixed-string encodings and
cross-package identity interning until these bounded experiments provide evidence.
Changing several structures at once would obscure which cost actually moved.
