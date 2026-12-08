# Pulse 04: Consumer adoption

Status: planned.

Preserve native/WASM semantic and serialization parity; measure full construction/conversion peaks and representative end-to-end workloads.

Validation: cargo fmt --check; cargo clippy --all-targets --locked -- -D warnings;
cargo test --locked; cargo run --locked -- check .; git diff --check.
For evidence, run release bench and validate-report on each raw report.
Consumer pulses must additionally run pinned consumer native/WASM/browser checks;
MISER's synthetic tests do not satisfy those gates.
