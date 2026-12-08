# Pulse 03: IceLines inventory

Status: in progress. Pinned source/corpus adapter and all-nine-crate ownership map implemented.
Rich native Tier-1 report and private map-capacity baselines remain pending.

Pin corpus and sources. Inventory all Rust crate owners, lifetimes, layout, capacity, and string cardinality before selecting a candidate.

Validation: cargo fmt --check; cargo clippy --all-targets --locked -- -D warnings;
cargo test --locked; cargo run --locked -- check .; git diff --check.
For evidence, run release bench and validate-report on each raw report.
Consumer pulses must additionally run pinned consumer native/WASM/browser checks;
MISER's synthetic tests do not satisfy those gates.
