# EXP023 native owner attribution

This is an isolated destructive diagnostic, not a production repository backend.
Run from a fresh clean MISER checkout on Windows with Rust1.95.0, an unchanged clean
IceLines checkout, and the retained restored75-package corpus (catalog SHA77114344).
All target paths below must be new; prepare/run reject existing output paths.

```powershell
$env:CARGO_INCREMENTAL='0'
$env:CARGO_PROFILE_DEV_DEBUG='0'
$env:CARGO_PROFILE_TEST_DEBUG='0'
$env:CARGO_BUILD_JOBS='1'
python adapters/native/prepare_owner_components.py <clean-icelines> target/exp023-consumer-v2
if ($LASTEXITCODE -ne 0) { throw 'Snapshot creation failed' }
New-Item -ItemType Directory target/exp023-bins
cargo +1.95.0 build --manifest-path target/exp023-consumer-v2/icelines-wasm/Cargo.toml --bin miser-owner-components --locked --offline --target-dir target/exp023-cargo -j 1
if ($LASTEXITCODE -ne 0) { throw 'Default build failed' }
Copy-Item target/exp023-cargo/debug/miser-owner-components.exe target/exp023-bins/default.exe
cargo +1.95.0 build --manifest-path target/exp023-consumer-v2/icelines-wasm/Cargo.toml --bin miser-owner-components --features sparse-storage --locked --offline --target-dir target/exp023-cargo -j 1
if ($LASTEXITCODE -ne 0) { throw 'Sparse build failed' }
Copy-Item target/exp023-cargo/debug/miser-owner-components.exe target/exp023-bins/sparse.exe
python adapters/native/run_owner_components.py <restored75-corpus> target/exp023-reports
if ($LASTEXITCODE -ne 0) { throw 'Native capture failed; preserve all logs' }
cargo +1.95.0 run --locked --example native_components -- target/exp023-reports
```

The caller substitutes absolute input paths for the angle-bracket placeholders.
Offline builds require dependencies already cached; use the original consumer lock,
never update it to make a run pass. Source snapshot copies all tracked native crates
and design schemas/data; append-only release hooks leave structs and original
functional paths unchanged. Allocator module is reused unchanged. Semantics are
checked before destruction on a separate engine, with inputs/output excluded from
the measured baseline. Fresh campaigns record the actual current producer revision
and binary hashes. Existing EXP023 receipts remain immutable; adapt output constants
under a new source revision before reusing a checkout containing these target paths.

[Results](../../evidence/EXP-023.md), [spec](../../experiments/EXP-023-native-owner-components.md),
[analysis](../../examples/native_components.rs). Native requested bytes never waive
the original whole-browser250MiB requirement or substitute for physical Android.
