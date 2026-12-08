# MISER operating context

Read AGENTS.md, README.md, PRODUCT_PLAN.md, context/waves/PHASES.md, the active
wave and pulse, .roles/ROLE.md, and the relevant experiment before changing work.

MISER is an independent private Rust space-efficiency lab. The safe library owns
synthetic representations. The native binary owns processes, filesystem checks,
and a small unsafe System allocator forwarding boundary. Neither depends on
IceLines or TRACKER at runtime. tracker.json owns task status; wave records explain
execution; experiment specs and raw reports own hypotheses and observations.

Initial local checkout: C:/src/MISER. This is not yet a TRACKER-managed submodule.
The proposed portfolio intake is docs/PORTFOLIO-INTAKE.md; do not call integration
done until the parent trackers and exact submodule pointer are actually committed.

Validation: cargo fmt --check; cargo clippy --all-targets --locked -- -D warnings;
cargo test --all-targets --locked; cargo run --locked -- check .; git diff --check.
Evidence checking: cargo run --release --locked -- validate-report FILE.
Full VTRACE tooling integration is deferred; experiment IDs, invariants, tests,
tracker tasks and review artifacts provide the initial explicit trace chain.

## Private publication exception

Owner: giodl73-repo. No public Pages deployment or public downloads in this foundation.
Native process isolation and allocator counters cannot be truthfully reproduced as
browser process memory measurements. A portable row-layout/parity explorer is feasible
but not yet built. Revisit at MISER-007 before public release, or earlier if the owner
requests a private/access-controlled demo. It must use the same safe Rust core in
WASM and label modeled storage separately from native measured allocations.

## Licensing

Software-only foundation: code, role/check instructions, experiment specs, reports,
and ordinary software documentation are MIT licensed. No substantial independent
essays, upstream datasets, or copied third-party prose are included. Reclassify scope
and preserve third-party grants before adding educational publications or datasets.
