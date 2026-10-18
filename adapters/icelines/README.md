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

