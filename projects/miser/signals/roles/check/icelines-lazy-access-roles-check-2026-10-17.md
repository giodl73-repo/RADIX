---
skill: roles-check
topic: icelines-lazy-access
date: 2026-10-17
roles_used: 6
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# EXP-005 borrowed-access prototype review

Scope: private Rust prototype, two actual cached payload families and native
indexed-row-store/query-projection measurements. Reviewed source, spec, clean
30-sample report, source audit, failed smoke, custody, design, pulse and tracker.
One agent applied six repository lenses; this is not independent review or
production migration approval.

Selected roles: layout (handle/scratch/store), measure (isolation and noise), safety
(lifetime/missingness), consumer (public APIs), teach (bounded comparisons), keeper
(provenance and next work).

| ID / role | Finding | Severity / state | Reference | Remedy / remaining condition |
|---|---|---|---|---|
| L1 layout | A smaller eager-to-lazy handle can still exceed direct borrowing | P2 resolved | raw native sizes / EXP-005 | Report all three: 8/112/16 bytes and scratch 102,792/1,439,088/205,584 |
| L2 layout | Proposed full player view grows from current shape | P3 documented | PlayerRef / evidence | Include identity/contract references: proposed 32 versus current 24; not a complete implementation |
| L3 layout | Accessor optimization does not fix dense store overhead | P3 retained | EXP-004/005 | Retain earlier dense regression; eager/lazy share the same owned store |
| M1 measure | Three-way forward/reverse is not fully counterbalanced | P2 resolved | run order / evidence | Preserve all 30 samples and explicitly state eager always middle; no causal speed claim |
| M2 measure | Wide timing ranges undermine speed conclusions | P3 retained | timing tables | Report medians/ranges, label no reliable speed conclusion; do not compare different EXP-004 workload |
| M3 measure | Query heap scratch is not total process/browser memory | P3 documented | measurement boundaries | Count full scratch and owned stores separately; leave engine/WASM/browser criterion open |
| S1 safety | Missing reports cannot be padded to expected full coverage | P2 resolved | initial smoke / rows / validator | Correct expectation to actual 910 RT / 895 TOI / 873 both; preserve gaps and failed smoke |
| S2 safety | Returned references must borrow owners rather than temporary keys | P2 resolved | lazy named lifetime / unit test | Store-bound lifetime tested; ordinary mutable borrowing protects live handles |
| S3 safety | Checksums alone could conceal semantic differences | P2 resolved | parity / projection tests | Exact complete field/JSON/projection comparisons precede timing; negative checker tests retain drift rejection |
| C1 consumer | Current public &SeasonStats cannot transparently become sparse | P3 adoption gate | source audit / migration design | Add facade over inline first, migrate real catalog/query/UI, then choose versioned API transition |
| C2 consumer | Append-only prototype lacks replacement/removal/window eviction | P3 adoption gate | design stage 3 | Prove slot repair, bounded refresh and owner release before actual backend adoption |
| C3 consumer | Actual typed reports are only partial rich-loader coverage | P3 documented | rows / evidence | No full loader, goalie-rich or MoneyPuck claim; native/WASM query/export/revision still required |
| T1 teach | Native compiler layouts could be mistaken for portable contracts | P3 documented | layout section | Label observed target/build only, not ABI or WASM sizes |
| T2 teach | Realtime season/date has weaker provenance than TOI | P2 resolved | report metadata / input notes | State RT season supplied by cache path; every TOI season checked; no contemporaneity claim |
| T3 teach | Retained-store percentage has a limited denominator | P3 documented | EXP-005 boundary | State private indexed store, identically cloned buffers and excluded inputs; not full repository savings |
| K1 keeper | New evidence must not overwrite prior negative evidence | P3 retained | exp004/005 files / custody | Separate immutable new report; preserve initial smoke coverage rejection |
| K2 keeper | A measured access experiment does not finish consumer task | P3 tracked | MISER-010 / pulse08 | Keep task in-progress and name lifecycle plus actual consumer/native/WASM gates |
| K3 keeper | Cached datasets are absent from the private software repo | P3 documented | README input hashes | Retain hashes/counts and commands; replay needs matching cache inputs; no source-data redistribution |

Roles: 6. P1: 0. P2: 6 resolved, 0 open. P3: 12 retained, documented or
tracked. Verdict APPROVED-WITH-CONDITIONS for the scoped native lab evidence.
Top finding: lazy access lowers scratch relative to eager views, but direct references
remain smaller and public API/update migration remains unproven. Consumer and
safety agree lifetime correctness does not establish update semantics. Measure and
teach agree timing and whole-browser improvements must not be inferred.

Three amendments incorporated:
1. Preserve actual missing/duplicate input coverage and realtime provenance limits.
2. Include direct borrowing, full proposed player-view size and noisy raw timings.
3. Document additive access, lifecycle and versioned API gates before storage adoption.

Validation: nine root and thirteen adapter tests; both fmt/Clippy; raw EXP-004 and
EXP-005 validators; repository/tracker checks. Native lab only: no hosted private-CI,
actual engine migration, WASM/backend, production deployment or Android acceptance.
