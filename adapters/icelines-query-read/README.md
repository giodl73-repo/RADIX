# Actual mutable query replay

This standalone native manifest pins IceLines PR112 at
`43629445b8cfa349bac77bd3acf86d940933e5e8`. The historical adapter and EXP008
consumer pin remain unchanged. All three probes reuse the same mutable tables,
slots and RowRef implementation; the actual-core trait binding lives in one shared
module. The build script enables the query-specific command without exposing old
report commands under the newer dependency graph.

```powershell
cargo test --manifest-path adapters/icelines-query-read/Cargo.toml --locked -j 1
cargo clippy --manifest-path adapters/icelines-query-read/Cargo.toml --all-targets --locked -j 1 -- -D warnings
cargo run --manifest-path adapters/icelines-query-read/Cargo.toml --locked -j 1 -- query-read CORPUS REALTIME_JSON TOI_JSON NEW_REPORT.json
cargo run --manifest-path adapters/icelines-query-read/Cargo.toml --locked -j 1 -- validate-query-read NEW_REPORT.json
```

Commit a clean MISER revision before replay. Report output is create-new only;
source cleanliness/revision are checked before and after. Corpus and cached report
hashes use existing pinned loaders. Inputs are not redistributed. To conserve
Windows disk space, use incremental off, one job and dev/test debug symbols off,
with a task-specific shared target directory. This is semantic checking, not a
memory/timing benchmark; build settings do not satisfy runtime resource targets.

For each resident window the probe borrows its own normalized PlayerIdentity by
full player/season/type key. The map deliberately retains all corpus identities
outside the tested stats stores; it is harness reference data, not a proposed
production cache/LRU or a measured memory optimization. Actual corpus contracts
are absent. No per-player-ID identity deduplication is performed.

The actual Constraint evaluator compares complete ordered matching full-key lists
for legacy PlayerView, generic mutable RowRef and dynamic borrowed readers. All
108 catalog stats, all bio fields and all Constraint variants are represented.
Evaluation uses a fixed 2026-01-02 anchor and each row's explicit season context.
Full row JSON and owner/slot/index invariants are checked at each of 81 checkpoints:
six cached-report mutation states and 75 base-package states with eight windows.

The real-input replay uses an empty provider because this corpus does not contain
per-game lines or career histories. It checks the evaluator's missing-provider
paths; it does not claim acquired positive boxscore/career coverage. Positive
provider paths, optional contracts and same-ID historical identities receive
separately labeled synthetic mutable unit tests. PR112 independently tests original
formula/evaluator behavior against a pre-edit golden. This probe isolates storage
access parity using those actual shared formulas.

The validator rejects malformed metadata, changed coverage/order/counts, invalid
digest shapes and inconsistent restoration. It checks report consistency, not
independent attestation or reconstruction of the private corpus. Engine/repository
ownership, roster/fetched-report eviction, source exports/revisions and full
native/WASM/browser/device resource acceptance remain separate. EXP004's dense
sparse-table regression remains relevant; no new space/speed saving is claimed.
