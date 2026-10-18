# Pulse15: actual prepared BrowserEngine sparse ownership

Port the safe dense owner-table algorithm into a separate production prepared-season
store. Preserve full StatsRepository and concrete-reference PlayerView APIs; share
borrowed query/catalog/goalie/pace formulas and exact player-detail serialization.
BrowserEngine selects the narrower owner only with sparse-storage; original source
packages, revision/export/refresh/eight-window/input policies remain unchanged.

EXP010 compares immutable original, migrated inline and opt-in sparse engines.
Nine clean-source fresh native runs pass all 78 observed states, 20 query profiles,
player details, metadata, exports, two imports, invalid refresh and reselection.
Retained requested bytes fall 38.09% at eight initial packages and 30.61% at the final
eight-window state. Query peaks are unchanged, with a small first-window cumulative
allocation regression retained. The lab/probes pass 73 test executions; consumer
workspace/core/query/data/both browser modes and Clippy pass. Four guard failures
are verified. See evidence/EXP-010.md and its custody/raw reports.

Actual browser-release WASM replay passes in four fresh processes: high-water
17,891,328 to 16,121,856 bytes (-9.89%). Direct comparison passes 1,560 queries,
51,435 details and 78 exports. Both feature modes compile for WASM; retained cache
failure/recovery becomes F11. Six-lens scoped review resolves all P2. No merge/publication or
whole-browser/device acceptance; MISER-004/MISER-010 stay in progress for broader owner,
rich-density and fixed 250 MiB/Android gates. No criterion waiver.

Consumer PR113: https://github.com/giodl73-repo/ICELINES/pull/113, stacked on PR112.
Measured Rust source is fc0d320b; evidence-only head148faa29 preserves those bytes.
