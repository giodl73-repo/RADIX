# MISER-EXP-002: IceLines whole-crate space inventory

Status: baseline inventory measured for the pinned 75-package base-data corpus.
All-nine-crate source ownership is mapped. Full rich-native/TUI/web/WASM runtime
coverage remains pending; no consumer savings claimed and no consumer source changed.

See [results](../evidence/EXP-002.md) and [next storage designs](research/2026-10-17-optimized-storage-design.md).
Initial source inspection: ICELINES master 663c4f29 and isolated implementation f84a4a33.
Pin a full source revision and data corpus hashes when executing this study.

## Questions in priority order

1. Inventory type size/alignment, row counts, vector capacity, string cardinality,
   owners, and lifetimes across core, data, query, sources, WASM, web, CLI, and fetch.
2. Inspect SeasonStats inline optional goalie/report fields. Prototype hot rows with
   sparse typed payload stores; preserve borrowed views, missing values, row order,
   team stints, and every native/serialized statistic.
3. Inspect ActivePackage retaining SeasonPackage plus normalized StatsRepository.
   Measure whether both representations are needed for all operations and revisions.
4. Measure dense rows plus key-to-row indices against repeated composite HashMap keys.
5. Inspect repeated TeamAbbr strings and per-package immutable identities. Do not
   merge versioned biographies or assume historical/unknown team codes are a fixed enum.

## Corpus and adoption gates

Record a corpus manifest with source/release/catalog revisions, package names, hashes,
seasons, row counts, licenses/access constraints, and toolchain. Start from the unchanged
75-package/eight-season workload; include goalie, empty, missing, historical, multi-stint,
and extension-report cases. Use a synthetic public fixture only as a smoke test.

Measure native retained/peak allocation and query/load/serialization timings. Measure
WASM linear memory, JS retention, and whole-browser memory independently with unchanged
acceptance conditions. Keep the existing 250 MiB whole-browser criterion; do not waive it
or shrink the workload. This study may improve Rust without meeting that browser budget.
Phone testing stays deferred until the user connects the Android device.

Adoption requires full native/WASM semantic and serialization parity, measured end-to-end
benefit, reviewed API/migration costs, and a reversal path. Try one representation at a time.
Second consumer: select RLINE or SLICE after the IceLines result; do not generalize from
one workload. FERRIS integration is a later explicit adapter, not a dependency of the lab.
