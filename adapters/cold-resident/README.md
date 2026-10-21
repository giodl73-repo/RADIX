# Isolated cold resident prototype

EXP024 adds cold-residents only to a fresh hash-pinned source snapshot. It is not a
production API/build option. Inputs: clean IceLines at the recorded source body hash
(e70e381b...), retained restored75 corpus/catalog77114344, Rust1.95.0/dependencies
cached for offline builds. Run from a fresh clean MISER checkout; target paths must
be new. Source/binary and raw hashes are retained in the experiment custody.

```powershell
$env:CARGO_INCREMENTAL='0'
$env:CARGO_PROFILE_DEV_DEBUG='0'
$env:CARGO_PROFILE_TEST_DEBUG='0'
$env:CARGO_BUILD_JOBS='1'
python adapters/cold-resident/prepare.py <clean-icelines> target/exp024-final
if ($LASTEXITCODE -ne 0) { throw 'Prepare failed' }
New-Item -ItemType Directory target/exp024-bins-v2
```

For each of default-warm(no feature), default-cold(cold-residents),
sparse-warm(sparse-storage), sparse-cold(sparse-storage,cold-residents), run these
commands sequentially, supplying the feature list via --features when nonempty:

```powershell
cargo +1.95.0 test --manifest-path target/exp024-final/icelines-wasm/Cargo.toml --lib --locked --offline --target-dir target/exp023-cargo -j 1
cargo +1.95.0 build --manifest-path target/exp024-final/icelines-wasm/Cargo.toml --bin miser-cold-residents --locked --offline --target-dir target/exp023-cargo -j 1
# Check exit0 before copying each binary, and use its exact variant name.
Copy-Item target/exp023-cargo/debug/miser-cold-residents.exe target/exp024-bins-v2/<variant>.exe
cargo +1.95.0 clippy --manifest-path target/exp024-final/icelines-wasm/Cargo.toml --bin miser-cold-residents --locked --offline --target-dir target/exp023-cargo -j 1 -- -D warnings
```

Use the same features for all three commands. Keep separate logs/binary hashes for
all4 variants; do not reuse a binary with a different label. Then, on a clean
committed producer, run:

```powershell
python adapters/cold-resident/run.py <restored75-corpus> target/exp024-reports
cargo +1.95.0 run --locked --example cold_residents -- target/exp024-reports
```

The wrapper currently uses exp024-final/bins-v2 and fresh output. Change constants
under a new source revision before another campaign in a populated checkout.
Never overwrite captured outputs; preserve failures. Native copied allocator has
only a safe signed observation method appended to the unchanged System forwarding
prefix. Query hashes are outside selection timing/peaks. Time is elapsed wall time,
not CPU ticks. No WASM/browser/mobile/default adoption follows from native success.
See [results](../../evidence/EXP-024.md) and [spec](../../experiments/EXP-024-cold-resident-native-prototype.md).
