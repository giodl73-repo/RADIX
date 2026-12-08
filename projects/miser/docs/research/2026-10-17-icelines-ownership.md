# IceLines ownership investigation

Question: which representation or duplicate ownership has enough measured cost
to justify the first real Rust optimization, and which crates would benefit?

Falsification: reject an assumed hotspot if measured retained/peak allocations,
occupancy, or cardinality make its end-to-end benefit too small, or its semantics
require retaining the current representation. No savings target is inferred from
EXP-001's synthetic percentage.

Source baseline: IceLines `663c4f2909905c9e1d3258e26478d36355d30f4a`, the remote
master revision observed for this study. The adapter pins that revision rather
than using the dirty C:/src/icelines checkout. Source links below are immutable.

## Workspace ownership map

| Crate | Persistent or substantial owners | Lifetime / temporary work | Investigation consequence |
|---|---|---|---|
| core | StatsRepository owns identities, season stats, contracts, roster maps, extra report blobs | Window LRU evicts stats; identities persist within a repository. PlayerView borrows identity/stats/contract. | Core representation changes benefit native and WASM; private capacity remains a measurement gap. |
| sources | SkaterBio, SkaterStats, GoalieStats and other decoded source schemas own strings | Deserialization arrays live until their loader releases them; browser retains base arrays. | Count actual capacities before selecting compact string encodings. |
| data | Normalizers construct owned identity, normalized names/headshot URL, SeasonStats and stints | Takes borrowed source rows; normalization clones/transforms strings into independent owners. | Shared native/browser normalization seam; no separate long-lived cache of its own. |
| query | QueryPlan/Constraint owns predicate trees, pattern strings, nested Vec/Box values | EvalCtx borrows DataProvider; execution uses borrowed PlayerViews plus temporary selector/result buffers. | Do not replace borrowed views with cloned full rows to simplify a storage migration. Query peaks need their own representative suite. |
| wasm | ActivePackage owns parsed SeasonPackage plus StatsRepository, revision and input-size metadata; BrowserEngine owns active plus resident windows | Load stages a complete replacement before trimming/replacing the previous window. Export and result serialization allocate outputs. | Quantify duplicate representation and construction peaks; export currently needs source records. |
| fetch | LoadOutcome owns repository and missing-source diagnostics; snapshot/store, source arrays and per-report indexes feed it | Loader holds decoded source arrays and HashMaps of borrowed rows while building normalized owners. Aggregate/career fan-out creates additional per-window work. | Browser base-package occupancy is not a native rich-report baseline. Inspect coexistence and source release before packing fields. |
| web | WebState shares repository/config using Arc<RwLock<_>>, paths via Arc | Handler borrowed views feed owned response/view models, templates, JSON. Cloning WebState clones Arcs, not whole repositories. | No evidence for a deep repository copy per request; measure response lifetimes and caches separately. |
| cli | TUI App owns screen states, headshot cache, career-loaded IDs and UI collections; commands orchestrate loaders | Repository, source loads, and output formatting can overlap; background loader hand-off matters. | UI cache size is not covered by the package probe. Keep UI work out of neutral storage kernels. |
| site | SiteBuilder owns path/season config | Build loads normalized repository and creates Markdown/HTML/navigation output buffers | Shares core gains; generation peaks must be measured independently from resident browser data. |

References (repository-relative paths at the pinned source revision):

- `icelines-core/src/stats_repository.rs`: StoredSeasonStats cfg, ownership fields,
  upsert/index/LRU behavior, borrowed PlayerView. WASM boxes SeasonStats; native
  stores it inline in the stats map. Native and WASM layouts must remain distinct.
- `icelines-core/src/season_stats.rs`: SeasonStats, nullable report payloads and stints.
- `icelines-core/src/identity.rs`: PlayerIdentity/PlayerBio merge semantics.
- `icelines-sources/src/schema.rs`: source rows and strings.
- `icelines-data/src/lib.rs`: identity/stats normalization and source-to-owned clones.
- `icelines-query/src/{plan,data_provider,executor}.rs`: query ownership and borrowing.
- `icelines-wasm/src/lib.rs`: SeasonPackage, ActivePackage, load_bytes, export_package,
  trim_resident, execute and owned PlayerRow results.
- `icelines-fetch/src/{stats_loader,aggregate}.rs`: load/normalization overlap and indexes.
- `icelines-web/src/state.rs`: shared server ownership.
- `icelines-cli/src/tui/{app,loader}.rs`: UI lifetime and hand-off.
- `icelines-site/src/builder.rs`: generation lifetime.

[Pinned source tree](https://github.com/giodl73-repo/ICELINES/tree/663c4f2909905c9e1d3258e26478d36355d30f4a).
The executable source inventory records every Rust file's immutable git blob ID,
size and crate, including tests/examples/cfg-disabled files. Those counts are
source coverage, not a count of runtime allocations or reachable types.

## Decisions pending measurements

1. Prototype hot core rows with sparse typed reports only if real layout and
   occupancy support it. Preserve absence, all field widths, team stint order,
   goalie discrimination, serialized values, and borrowed view interfaces.
2. Audit source-plus-normalized retention before removing either: exact source
   export, revisions and refresh safety are existing features, not accidental costs.
3. Compare dense rows plus key-to-index lookup against the current native inline
   HashMap only after measuring map capacity and rebuild/query costs.
4. Intern repeated short team codes only if table/slot costs beat current string
   content and capacity. Preserve historical, unknown and multi-team values.
5. Treat cross-package identities as versioned. Identical player IDs do not prove
   identical bios; count semantic versions before proposing shared storage.

The first report is a baseline inventory, not an optimized candidate or a consumer
adoption recommendation. Full native Tier-1 report coverage and private map capacity
remain explicit work in MISER-003. The existing browser budget and Android deferral
are unchanged.
