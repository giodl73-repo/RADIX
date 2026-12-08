# Actual IceLines catalog adoption probe

This separate native manifest pins IceLines PR #111 at
`fdd9f9b9cbc5bafc7d88b53536ed4a7706118d2c`. Its build script enables only the
`miser_core_read` compilation configuration. It reuses the original adapter's
mutable storage and borrowed handles directly; it does not copy storage code or
catalog formulas. The historical adapter keeps its original git revisions and
lockfile. Its default and all-features builds do not enable this configuration.

The binary accepts only the new command, preventing historical report commands
from labeling newer consumer code with the older baseline revision.

```powershell
cargo test --manifest-path adapters/icelines-read/Cargo.toml --locked -j 1
cargo clippy --manifest-path adapters/icelines-read/Cargo.toml --all-targets --locked -j 1 -- -D warnings
cargo run --manifest-path adapters/icelines-read/Cargo.toml --locked -j 1 -- core-read CORPUS REALTIME_JSON TOI_JSON NEW_REPORT.json
```

Commit a clean MISER revision before recording a report. Corpus and both cached
report hashes are checked by the existing loaders. No input datasets are included.
Outputs use create-new semantics. This is deterministic semantic checking, not a
benchmark: profile and platform are recorded, but no memory or speed result is
inferred. Symbol-free development builds can reuse a task-specific target cache.

The probe compares full typed rows and JSON, all 108 optional catalog f64 bit
patterns through generic and dynamic readers, and eight actual boolean filters.
Six cached-report mutation states and the final 75-package sweep also compare all
108 complete stable sort orders using full player/season/type keys. Each of the
75 base-package checkpoints checks the complete resident store with an eight-window
limit. Owner/slot/index invariants are checked throughout. A synthetic dense-payload
unit case covers all eight payload kinds and refresh back to missing payloads.

Comparison uses the same actual core formulas on inline and sparse data to isolate
storage-access parity. The independent pre-refactor formula oracle remains in
PR #111's consumer tests. This probe does not migrate the full identity/contract
query executor, repository rosters/reports, BrowserEngine, or WASM. Earlier sparse
memory results remain private storage experiments. The 250 MiB browser target
remains unchanged and unmet.
