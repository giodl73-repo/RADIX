# Pulse 02: Synthetic evidence

Status: measured.

Record sparse, dense, absent, and zero-row cases from the same clean source revision; preserve all samples and timing caveats.

Validation: cargo fmt --check; cargo clippy --all-targets --locked -- -D warnings;
cargo test --locked; cargo run --locked -- check .; git diff --check.
For evidence, run release bench and validate-report on each raw report.
Consumer pulses must additionally run pinned consumer native/WASM/browser checks;
MISER's synthetic tests do not satisfy those gates.
