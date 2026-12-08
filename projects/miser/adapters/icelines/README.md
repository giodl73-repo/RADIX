# Pinned IceLines inventory adapter

EXP010 adds `browser-storage CORPUS NEW_REPORT.json` for the actual BrowserEngine.
It measures first-eight/full-75 owner construction and separate 20-query scratch,
then checks all 75 windows, complete query results/player details, metadata,
canonical exports, two local imports, failed refresh and resident reselection.
The Rust harness prepares authenticated input buffers outside measured scopes and
refuses dirty-source runs or output overwrite. This command on this manifest uses
the historical pin below. Comparing newer consumers requires explicit clean local
dependency bindings, identical non-consumer lock records, recorded source/manifest/
lock/executable hashes, and sparse-storage enabled only for the candidate. Preserve
the original pin and lockfile. Repeat fresh processes in alternating order; debug
and release observations are separate and native requested bytes are not WASM/RSS
or browser resource acceptance. See [the experiment spec](../../experiments/EXP-010-browser-storage.md).

This standalone native binary depends on IceLines revision
`663c4f2909905c9e1d3258e26478d36355d30f4a`. It is outside the main lab's dependency
graph and default CI. Its committed lockfile pins its own dependency resolution;
this is not a claim to reproduce a production IceLines binary's dependency graph.

From the MISER root:

```powershell
cargo build --release --locked --manifest-path adapters/icelines/Cargo.toml --target-dir target/icelines-probe
target/icelines-probe/release/miser-icelines.exe sources C:/path/to/ICELINES target/sources.json
target/icelines-probe/release/miser-icelines.exe C:/path/to/catalog-directory target/inventory-001.json
target/icelines-probe/release/miser-icelines.exe validate target/inventory-001.json
```

On Unix use the same binary without `.exe`. `sources` reads immutable git objects
at the pinned revision, including all nine workspace crates; it does not read
dirty working-tree source. The runtime command requires exactly the existing 75
uncompressed season packages and `catalog.json`. It validates every package's
SHA-256, size, header, and source-record counts before accepting an inventory.
The catalog itself is pinned to SHA-256
`8d18e4e646d40197bde3048a0d1b3c8dffa7258aeb6d921ebd237088f542dab6`,
from the retained `75e6ba97` browser artifact. Catalog skater counts mean distinct
bio player IDs, not raw source rows; duplicate source records are preserved.
It has no fetching capability and does not redistribute the corpus.

The runtime report includes native type size/alignment and field offsets, source
array capacities, normalized stint/string capacities, string cardinality,
optional-field occupancy, and requested-allocation scopes for parsing,
normalization, first-eight-window engine loading, and the full catalog sweep.
It observes identity semantic versions across packages without publishing names
or the identity records themselves.

All 75 source input buffers, filesystem I/O, hashing, output JSON, and report
inventory structures are outside allocation scopes. Measurements are incremental
requested allocations above those already-live values. They are not process RSS.
The parsing scope retains the parsed source package; normalization borrows that
package and retains a repository; actual engine scopes use the unmodified pinned
`BrowserEngine::load_bytes` and retain its full source-plus-normalized state.
Any lazy global allocation within a scope is included; ownership is not inferred
from allocator counters. Realloc internal copies and allocator overhead are excluded.

The decomposition adapter follows the pinned engine's duplicate/normalization
policy through public APIs. It checks the skater/goalie ID sets and GP/G/A/P totals
against actual engine queries for every package. This is a check of the inventory
adapter, not full semantic parity proof for a storage migration. The real engine
sweep does not use this decomposition to load data.

`validate` checks report identity, pinned corpus, sample bounds, manifest IDs,
row occupancy, totals, and resident-window limits. It does not re-attest the
measurements or independently fetch/re-hash the corpus; use a fresh inventory run
for that. Immutable source inventory is a different scope and is not accepted as
a runtime allocation report.

The engine sweeps retain its existing eight-window/64 MiB-input limits. First
eight means the first eight catalog entries, not an arbitrary favorable subset.
The 75-package sweep ends with the natural last resident windows. This does not
reproduce the browser's import, restart, and warm-query acceptance sequence.
The corpus contains base bios/stats/goalies, not every native Tier-1 report.
Private HashMap capacities are unavailable through public APIs; do not invent
them or assume `size_of` includes heap pointees.

Run the binary three times in fresh processes, retain every report, and compare
requested bytes separately from noisy timings. Record a clean MISER code revision
before representative runs. Raw results identify the embedded adapter lock hash.

Checks:

```powershell
cargo fmt --manifest-path adapters/icelines/Cargo.toml --check
cargo clippy --manifest-path adapters/icelines/Cargo.toml --all-targets --locked --target-dir target/icelines-probe -- -D warnings
cargo test --manifest-path adapters/icelines/Cargo.toml --locked --target-dir target/icelines-probe
```

Native end-to-end loading of richer reports, private map-capacity accounting,
consumer migration parity, and WASM/browser measurements are separate gates.

## EXP-003 stint capacity comparison

```powershell
target/icelines-probe/release/miser-icelines.exe stints C:/path/to/catalog-directory 5 target/stints-001.json
target/icelines-probe/release/miser-icelines.exe validate-stints target/stints-001.json
```

Before timing, construct both variants from original source and compare every
SeasonStats field plus sorted, complete identity/stats JSON for all 75 packages.
The only candidate change is `team_stints.shrink_to_fit()` on each finalized row,
before repository insertion. No cloned baseline is used for measurement.

Each AB/BA round launches a fresh process per variant. Source packages are parsed
and hashed outside all allocation/timing scopes. One scope constructs the first
eight repositories; another sweeps all 75 while retaining eight and staging a
ninth before eviction. This is a normalized-repository window harness, not the
actual BrowserEngine or its source export/revision/refresh implementation. It
preserves the same repository APIs, data and lookup/index behavior for both arms.
The source package owners remain outside both measured scopes equally.

Construction records requested allocations and peaks. A separate scope measures
20 sorted row/stint traversals with borrowed rows; another serializes complete
normalized identities/stats, including output buffers. The query checksum and
normalized serialization hash must match across variants and repetitions.
Normalized serialization is not interchange package export. Snapshot sorting and
temporary pointer vectors are included in serialization measurements.

First-eight measurement precedes the sweep in each child; any shared initialization
inside a scope is included. Realloc counts are included as successful allocation
calls; allocator-internal copying/metadata remains invisible. There is no migration
of a previously loaded baseline into a candidate: each variant constructs directly.
No savings or timing threshold is enforced; a regression remains valid evidence.
Native rich reports, WASM allocator/linear memory, real engine end-to-end loading,
and browser acceptance remain adoption gates.

## Actual consumer engine comparison

```powershell
target/icelines-probe/release/miser-icelines.exe build-consumer C:/path/to/clean-consumer target/consumer-probe
target/consumer-probe/target/release/miser-icelines-consumer.exe C:/path/to/catalog target/candidate-engine.json
target/icelines-probe/release/miser-icelines.exe C:/path/to/catalog target/control-engine.json
target/icelines-probe/release/miser-icelines.exe compare-engines target/control-engine.json target/candidate-engine.json
```

The builder refuses a dirty consumer and rechecks its source revision/cleanliness
after compilation. A generated manifest binds all IceLines crates to that explicit
checkout while preserving non-consumer versions/checksums from the adapter lock.
It builds into a separate directory, offline and locked, and embeds consumer source,
manifest, and resolved-lock hashes in the report. This is the actual engine library
code with MISER instrumentation, not a production executable dependency-graph claim.

New engine reports hash canonical source-package exports and complete skater/goalie
query results (including order and metadata) for all 75 packages, and verify each
engine revision against input SHA-256. `compare-engines` requires matching manifests
and all these semantic observations. Earlier inventory reports without semantic
fingerprints cannot satisfy this comparison. Allocation scopes still exclude file
I/O/source buffers and measure actual native BrowserEngine construction/retention.
Browser/WASM evidence is recorded separately; no forced garbage collection or changed
resource criterion is implied by this native comparison.



## EXP-004 private typed sparse row stores

```powershell
target/icelines-probe/release/miser-icelines.exe sparse C:/path/to/catalog-directory 5 target/sparse-001.json
target/icelines-probe/release/miser-icelines.exe validate-sparse target/sparse-001.json
```

This is a private native prototype using pinned actual SeasonStats and payload
field types. It compares an indexed Vec<SeasonStats> with indexed hot rows and
eight separately typed payload vectors. Both own the same key-to-row HashMap,
keys, cloned strings and stints. Table Vec capacity and all measured heap lookup
costs are included; table owner metadata size is reported separately (stack).
Input normalization and original source owners are outside both measured scopes.
Cloned inner buffer capacities are standardized deliberately in both arms, so this
is neither an unchanged production-repository baseline nor an EXP-003 benchmark.

All 75 real packages undergo full-field, index and complete row-JSON parity before
measurement. Each fresh child measures the same 6,304 first-eight rows. Cases are
`base` (unchanged real rows), `rich-synthetic` (synthetic skater/goalie report fields
on the corresponding row kinds), and `dense-stress-synthetic` (all payload kinds
on all rows, deliberately unrealistic, only a layout stress boundary). Enrichment
is not fetched NHL report data and does not validate loader rules or domain legality.
Each case alternates inline/sparse process order across 2..10 repetitions.

Measurements cover direct construction, 20 key-lookup/points-sort/stint traversals,
complete borrowed-view JSON serialization, and full materialization into owned
SeasonStats rows. The candidate's extra conversion scope builds and retains both
indexed stores simultaneously, including duplicate strings/stints. Input buffers
remain excluded equally; allocator metadata and internal realloc copying are not
observed. Requested allocation bytes and timings are not RSS or browser memory.

The borrowed view preserves field access without a per-query full-row clone, but
cannot supply existing public &SeasonStats references. Both benchmark arms use this
view seam; results do not establish the cost versus current PlayerView consumers.
Production source/export/revision parity, real rich reports, actual engine queries,
WASM and browser effects, migration/API design, and physical Android remain gates.
No speed or memory-improvement threshold is imposed by the report checker.


## EXP-005 lazy borrowed access with actual cached payloads

```powershell
target/icelines-probe/release/miser-icelines.exe access C:/path/to/catalog C:/path/to/realtime.json C:/path/to/timeonice.json 5 target/access-001.json
target/icelines-probe/release/miser-icelines.exe validate-access target/access-001.json
```

Inputs are explicitly hash-pinned historical cache files: realtime array
048d8b6c9c7e30f01f0e1f137210c49321b78c27789f705656a884396dc12b65 and
TOI envelope 117487479617cd07c8c3f0bbfa5ec4af3d1be6c85861abf79f9626cd13e5c689.
Both have 940 input rows, with duplicate player IDs collected last-row-wins using
the pinned normalizer's map convention. On the 20252026 regular package, 910 of
933 skaters match realtime, 895 match TOI and 873 match both. Missing inputs stay
absent. TOI seasonId is validated on every input row. Realtime has no seasonId:
its 20252026 regular context comes from the supplied historical cache path and
cannot independently prove the season or a common observation date. Data is not
copied into this repository and no network refresh occurs.

Both first-eight cases retain 6,304 normalized rows: `base` is unchanged;
`cached-reports` reconstructs only the corresponding regular-season skater rows
through actual pinned build_skater_stats with typed realtime/TOI inputs. Other
report families remain absent, and all other windows/goalies retain baseline
normalization. This is partial actual typed-report coverage, not full native
snapshot-loader or NHL acquisition validation.

Fresh children alternate forward/reverse triplets: inline direct &SeasonStats,
sparse eager View, sparse lazy RowRef. Before timing, all cases require full
field/index/JSON parity and exact complete sorted query projections. Measured
queries perform the same key lookup, GP >= 10 filtering, points/key sorting and
projection traversal, 20 times. Hot projections read key, GP, points and last-stint
team. Report projections additionally read hits, blocks, TOI, nullable OT TOI and
fractional shifts; absence and zero have distinct checksum tags. Query results
are a private harness projection, not full IceLines executor/catalog results.

Input reports, normalized source rows and query keys are outside allocation/timing
scopes equally. Constructed stores include indices and owned cloned contents.
Query scopes include scratch vectors and stable-sort temporary storage, return no
owned rows, and must retain zero requested bytes. Full normalization/JSON/projection
hashing is checked outside query timing. Profile order is fixed hot then report;
triplets alternate, not a randomized full three-way Latin square. Retain raw runs,
including negatives; results are requested allocations, not process/WASM/browser
memory. The proposed PlayerRef size includes identity/contract pointers but those
owners and their lookup/render work are not part of these queries.

See the [borrowed API migration design](../../docs/research/2026-10-17-borrowed-storage-seam.md).


## EXP-006 mutable dense payload ownership

```powershell
target/icelines-probe/release/miser-icelines.exe lifecycle C:/path/to/catalog 5 target/lifecycle-001.json
target/icelines-probe/release/miser-icelines.exe validate-lifecycle target/lifecycle-001.json
```

A new private mutable store pairs each dense typed payload with a usize row-owner
back-reference. Slots retain checked NonZeroU32 widths; payload types are unchanged.
Replacement checks every affected table length before mutation, drops old payloads,
and repairs the moved payload's row slot after swap removal. Row removal also repairs
the row-key lookup and all payload owner indices when the last hot row moves.
Window eviction removes matching season AND type rows. This is not the immutable
EXP-004/005 table implementation and has additional owner/padding costs.

The equivalent inline arm owns mutable Vec<SeasonStats> and a full key index, with
the same replacement/row-swap/window semantics. Both arms clone source-owned stints
and strings identically. Identities, roster/contract/fetched-report maps, actual
StatsRepository LRU/API and BrowserEngine source/export owners are absent from both.

The workload sweeps the pinned 75-package corpus four times. Each package window
receives base -> synthetic rich -> base -> synthetic rich rows (778,784 total
upserts). Synthetic enrichment exercises all typed payload families, including
owned goalie-bio strings, but is not actual fetched rich data. Retain eight windows,
staging a ninth before eviction. This outer harness policy is explicit, not a claim
that StatsRepository's internal eviction order is reproduced.

Before measurement, a full sweep compares every typed field, indexed row and
complete sorted JSON through every transition and eviction, checks private owner-slot
invariants, and verifies evicted keys are absent. Unit tests mix inserts/refreshes/
removals/regular-playoff eviction with all-fields synthetic stress and check full
reference parity after every step. A 1,000-refresh test checks bounded record/capacity
counts. Checked slot-width failures happen before mutating replacement; panic/OOM
rollback is not promised.

Each fresh child records 300 checkpoints after eviction, including allocated
requested bytes, row capacity, payload live counts and table capacities. Observation
storage is preallocated outside the measured scope; counter reads do not allocate
or reset the peak. Mutation scopes include cloned contents, index/table/vector
capacity, window bookkeeping and checkpoints. The ninth-window transients are
included in the scope's peak, although not a post-eviction checkpoint. Native
elapsed time includes diagnostic collection: inline scans rows for payload counts,
sparse reads table lengths. It is not a pure or equivalent-probe update-latency
benchmark. No speed threshold or speedup claim is made.

Full final semantic verification runs outside mutation timing/allocation scopes.
After dropping the store and window deque, requested-byte count must return exactly
to the preconstruction baseline. The digest stays stack-owned until this observation;
its reporting String is allocated afterward. Retained spare capacity while a store
is alive is distinguished from leaked live payloads; requested allocations exclude
allocator metadata, process RSS and WASM/browser infrastructure. Repeated snapshots
bound this workload, not arbitrary future inputs or all forms of leaks.


## EXP-007 common borrowed reads after mutable-store churn

```powershell
target/icelines-probe/release/miser-icelines.exe mutable-read C:/path/to/catalog C:/path/to/realtime.json C:/path/to/timeonice.json 5 target/mutable-read-001.json
target/icelines-probe/release/miser-icelines.exe validate-mutable-read target/mutable-read-001.json
```

The existing private RowRef enum now has inline, immutable sparse, and mutable
owner-table variants. All eight typed payload accessors, hot metadata and read
projection functions share the same facade; mutable reads resolve dense owner-entry
values directly, with no assembled-row clone cache. Visibility is confined to the
adapter's modules. This is not a public IceLines facade or production backend.
Adding a variant can change native handle layout; every new report records that
size instead of reusing EXP-005's older two-way handle measurement.

Preflight rechecks all 75 packages through EXP-006 transitions/evictions using
mutable borrowed reads. It also compares six actual cached-report first-eight
states: base, report refresh, every-seventh-row removal, restore, eviction of the
first sorted row's season/type window, and restore. Exact typed rows, keyed borrows,
complete JSON and ordered hot/report projections are compared for direct inline,
inline common facade, mutable eager and mutable lazy paths. Removed/evicted keys
must not be borrowable. Underlying owner-slot/index validation remains enabled.

Each fresh child performs the same construction/churn sequence, then compares
inline direct, mutable eager, or mutable lazy query access. Forward/reverse triplets
alternate for 2..10 rounds (eager is always middle). The 6,304 source rows and pinned
actual realtime/TOI inputs are the same as EXP-005, including partial matches and
historical realtime season context. Input normalization and report buffers remain
outside all measurement scopes equally. Construct/churn allocation includes owned
rows, index/tables, cloned buffers, replacements, removals and restoration. Query
measurement uses the exact shared GP >= 10/sorted projection implementation from
EXP-005, without domain logic copied into a new implementation.

A separate traversal resolves every field to references on the stack and folds key/
payload-presence checksums, returning a scalar. The validator requires zero retained,
peak, cumulative allocation bytes and calls for this walk in every variant. Complete
field-value parity is checked separately by exact JSON and typed equality, not just
this checksum. Query scope includes vector/sort scratch and must retain zero bytes.
This does not assert queries have zero temporary allocations.

Raw measurements are native requested allocations and noisy times; no automatic
speed or savings threshold. Queries still are private projections, not the real
IceLines catalog/executor. EXP-006 covers repeated refresh/drop separately; this
pulse verifies connected reads without claiming new actual-engine/native-WASM/
export/revision/whole-browser acceptance. Replaying actual report inputs requires
the matching cache files; no dataset contents are redistributed.
