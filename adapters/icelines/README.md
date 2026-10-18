# Pinned IceLines inventory adapter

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
