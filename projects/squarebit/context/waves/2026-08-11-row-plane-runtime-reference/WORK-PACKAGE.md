# WP-SQ-072: row/plane runtime bakeoff reference

## Objective

Implement the smallest complete Rust reference that satisfies WP-SQ-071:
exact packed-nibble/bitplane/eager-dual storage, deterministic runtime
workloads, conversion-aware policy measurement, canonical digests, and held
reporting until a release-mode second-process result exists.

## Delivered

- `src/row_plane_runtime.rs`:
  - exact 128-item/4-dimension packed nibbles, four `u128` planes, and eager
    dual storage;
  - typed row-to-plane and plane-to-row conversions with exact 64-byte reads,
    64-byte writes, and 128-byte peak-live accounting;
  - deterministic sparse/medium/dense initial states, frozen row ordinals, and
    frozen selection masks;
  - fixed-row, fixed-plane, eager-dual, and selected execution traces plus
    evaluation-only oracle reconstruction, deterministic statistics,
    dominance, and second-process reproduction checks.
- `src/bin/row_plane_runtime_report.rs`: report CLI with default accepted mode,
  explicit `--quick` held diagnostics, and `--reproduce-against REPORT.txt`
  for second-process admission.
- `tests/row_plane_runtime.rs` plus module-internal reproduction tests:
  round-trip, footprint, equality, selector invariance, coherence,
  malformed-input, dominance, quick-hold, synthetic accepted/held, and
  mutation-rejection coverage.

## Held

- any admitted runtime bright-spot result before a release-mode accepted report
  is reproduced by a second independent process;
- any universal row/plane superiority claim outside the frozen densities,
  workloads, and phase lengths;
- any device, energy, novelty, or production database claim.

## Exit gate

- repository validation passes;
- the retained quick diagnostic remains held;
- a release-mode accepted report is retained under `target/research/`;
- a second independent process reproduces all dominance directions;
- no unresolved critical or major post-implementation finding remains.

## Measured disposition

The final two-process pair shares benchmark identity
`c02b42ecdc535b7d37dacdc16260d2f24e8125163274144466acb9e0c2743f68`.
Sparse, medium, and dense decisions reproduce. Selected is nondominated on both
owner fixtures but has zero strict phase-shift wins, so adaptive switching is
classified null.
