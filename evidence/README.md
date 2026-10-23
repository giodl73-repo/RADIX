# EXP-001: sparse typed payloads

Measured on Windows x86_64, Rust 1.95.0, release profile, System allocator wrapper.
Source: `fa5ed21aa14c11ceecd33bd0b81c4d0f232a7855`, clean for every run.
Seed 42; five fresh-process samples per variant for each 20,000-row workload,
alternating AB/BA. Empty workload has two samples per variant. JSON contains all
samples, compiler details, allocation counts, times, and semantic digests.

| Payload occupancy | Inline requested bytes | Sparse requested bytes | Reduction | Allocation calls inline / sparse |
|---|---:|---:|---:|---:|
| Goalie every 20; report every 10 | 6,240,000 | 800,000 | 87.18% | 1 / 3 |
| Both present on every row | 6,240,000 | 6,080,000 | 2.56% | 1 / 3 |
| Both absent | 6,240,000 | 320,000 | 94.87% | 1 / 1 |
| Zero rows | 0 | 0 | undefined | 0 / 0 |

All samples agree on retained bytes. Peak requested bytes equal retained bytes
for these direct-to-final-capacity constructions; this does not bound migration
peaks with two representations resident. MB here is decimal; JSON units are bytes.

| Workload | Median construction inline / sparse (ns) | Median full-decode query inline / sparse (ns) |
|---|---:|---:|
| Sparse | 1,183,700 / 309,600 | 248,800 / 145,500 |
| Dense | 1,205,500 / 1,179,100 | 1,025,100 / 1,024,600 |
| Absent | 1,151,600 / 201,500 | 236,500 / 80,400 |

Timings are exploratory short single-pass measurements on this machine with
instrumentation overhead, no CPU isolation, and no statistical speedup claim.
Dense query timings are effectively similar at this resolution and noise level.
The candidate adds two allocations in sparse/dense cases. Near-total occupancy
mostly erases its byte advantage. Slot indirection can cost more on other queries;
this workload does not establish a universal container recommendation.

- [Sparse raw report](exp001-sparse-windows-001.json)
- [Dense raw report](exp001-dense-windows-001.json)
- [Absent raw report](exp001-absent-windows-001.json)
- [Empty raw report](exp001-empty-windows-001.json)

Reproduce from the recorded revision using:

```powershell
cargo run --release --locked -- bench 20000 42 20 10 5 target/new-sparse.json
cargo run --release --locked -- validate-report target/new-sparse.json
```

Change the occupancy arguments to `1 1` or `0 0` for dense/absent. For empty use
`bench 0 42 0 0 2 target/new-empty.json`. Never overwrite a previous report.

Every raw report passed schema/order/semantic validation. Field-level tests cover
240 configuration combinations (5 row counts x 3 seeds x 4 x 4 occupancies), including
zero, dense, missing, and wrapping generator seeds. The fresh-process calibration
checks requested bytes and allocation calls across 18 variant/workload combinations.

This is a measured synthetic native result. No IceLines, WASM, Chrome, Android,
RSS, allocator metadata, or serialization saving has been established. Complete
measurement boundaries and attestation limits are in [MEASUREMENT](../docs/MEASUREMENT.md).

EXP-004: [native typed sparse row stores](EXP-004.md), [raw repeated samples](exp004-sparse-windows-001.json), [custody](exp004-custody.json), and [six-role review](../signals/roles/check/icelines-sparse-rows-roles-check-2026-10-17.md). Real-base benefit, dense memory regression and rich-query timing tradeoff are retained; adoption stays open.

EXP-005: [lazy borrowed access and actual cached reports](EXP-005.md), [raw samples](exp005-access-windows-001.json), [source audit](exp005-api-audit.json), and [custody](exp005-custody.json).

EXP-005 [six-role review](../signals/roles/check/icelines-lazy-access-roles-check-2026-10-17.md) scopes approval to native lab evidence and preserves lifecycle/API gates.

EXP-006: [mutable lifecycle evidence](EXP-006.md), [all raw samples/checkpoints](exp006-lifecycle-windows-001.json), [custody](exp006-custody.json).

EXP-006 [six-role review](../signals/roles/check/icelines-lifecycle-roles-check-2026-10-18.md) approves scoped lab evidence; actual repository/API/native/WASM gates stay open.

EXP-007: [connected mutable borrowed API](EXP-007.md), [raw samples](exp007-mutable-read-windows-001.json), [custody](exp007-custody.json).

EXP-007 [six-role review](../signals/roles/check/icelines-mutable-read-roles-check-2026-10-18.md) approves scoped private integration and retains actual consumer migration gates.

EXP-008: [actual core catalog binding](EXP-008.md), [81 semantic checkpoints](exp008-core-catalog-windows-001.json), [custody and validation logs](exp008-custody.json), and [six-role review](../signals/roles/check/icelines-core-catalog-binding-roles-check-2026-10-18.md). This is native semantic parity, not a new resource benchmark.

EXP-009: [actual mutable Constraint binding](EXP-009.md), [81 identity-aware checkpoints](exp009-mutable-query-windows-001.json), [custody](exp009-custody.json), and [six-role review](../signals/roles/check/icelines-mutable-query-roles-check-2026-10-18.md). Native query/storage parity passes; production ownership and resource gates remain.

EXP-025: [cold resident actual WASM](EXP-025.md), [generated summary](exp025-summary.json), [exact custody](exp025-custody.json), [six-role review](../signals/roles/check/cold-wasm-roles-check-2026-10-20.md). All36 fresh Node scopes pass native parity and memory/latency screens; no whole-browser/adoption claim.

EXP-026: [full Chromium cold comparison](EXP-026.md), [raw-derived summary](exp026-summary.json), [custody](exp026-custody.json), [six-role review](../signals/roles/check/cold-browser-roles-check-2026-10-20.md). Functional browser suites pass; mixed OS memory directions and original budget/timing failures are retained; candidate not adopted.

[Current validation completion audit](VALIDATION-AUDIT-2026-10-20.md) rechecks raw blank/full sums and current CI/tooling state; [audit/tooling/check custody](validation-audit-custody-20261020.json). All original gates stay intact pending owner metric/account clarification; no completion claim.

EXP038: [native loader/career validation](EXP-038.md), [raw custody](exp038-custody.json), [summary](exp038-summary.json). Completed with an opt-in-only decision; the all-pairs default latency screen is not cleared.
