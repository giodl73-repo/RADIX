# Pulse 05: real stint capacity experiment

Status: measured, native lab scope complete (MISER-009 / EXP-003).

Change only finalized stint Vec capacity. Construct original baseline and candidate
directly, compare all normalized fields/JSON, then measure fresh-process AB/BA
first-eight and full-75 normalized-repository window harnesses.

Results: evidence/EXP-003.md. Native retained/peak savings are measured; allocation
calls and cumulative bytes rise; query/serialization timing has overlapping variation.
Actual IceLines source is unchanged. Production native/WASM/browser gates remain
under MISER-004 before any adoption; sparse typed reports remain MISER-010.

Validation: cargo fmt --check; cargo clippy --all-targets --locked -- -D warnings;
cargo test --locked; cargo run --locked -- check .; adapter fmt/clippy/test via
adapters/icelines/README.md; validate-stints on retained raw report; git diff --check.
