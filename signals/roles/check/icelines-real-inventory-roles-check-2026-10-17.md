---
skill: roles-check
topic: icelines-real-inventory
date: 2026-10-17
roles_used: [layout, measure, safety, consumer, teach, keeper]
p1_count: 0
verdict: APPROVED
---

# IceLines inventory review

Artifact: pinned Rust consumer adapter, native reports, all-nine-crate ownership
map, and proposed EXP-003/004 designs. One agent applied six lenses; no claim of
independent reviewers. Measurement revision 4a73716 and subsequent validator-only
amendment reviewed. Selection and findings follow.

## layout: native layout, capacities and ownership

| ID | Finding | Severity | Section | Recommendation / disposition |
|---|---|---|---|---|
| L1 | 816-byte native rows include 660 bytes of optional fields; base corpus is not a rich-report population | P3 | evidence/EXP-002.md | Keep native/WASM and base/rich reports distinct; documented. |
| L2 | First-eight stint spare capacity is 1,914,192 bytes | P3 | EXP-003 | Prototype direct finalization; do not book this as achieved savings. |
| L3 | Cloning rows can remove baseline spare capacity before measurement | P2 resolved | design/PITFALLS.md F09 | Require direct construction and preserve original capacities; design amended. |

## measure: resource boundaries and reproducibility

| ID | Finding | Severity | Section | Recommendation / disposition |
|---|---|---|---|---|
| M1 | 41,006,884 bytes of input buffers and I/O are outside measured scopes | P2 resolved | adapter README; raw reports | Explicit incremental requested-byte scope; no RSS/browser claim. |
| M2 | Adapter lock resolution differs from production dependency graph | P2 resolved | adapter Cargo.lock; report provenance | Pin source and own lock separately; embedded lock hash and caveat added. |
| M3 | All three runs agree on bytes; timings vary | P3 | three native raw reports | Retain all runs; report exploratory timing without speedup claims. |

## safety: validation and semantic limits

| ID | Finding | Severity | Section | Recommendation / disposition |
|---|---|---|---|---|
| S1 | Catalog skaters counts distinct bio IDs rather than raw rows | P2 resolved | adapter run; duplicate-bio test | Preserve duplicates; validate distinct ID count and last-row-wins policy. |
| S2 | Decomposition parity checks IDs and GP/G/A/P only | P2 resolved | check_engine; adapter README | Bound claim explicitly; full-field migration parity remains mandatory. |
| S3 | Report validator needed explicit build/layout checks | P2 resolved | validate_report and rejection tests | Require provenance fields, field bounds, occupancy, counts and resident limits; tested. |

## consumer: real adoption and compatibility

| ID | Finding | Severity | Section | Recommendation / disposition |
|---|---|---|---|---|
| C1 | PlayerView exposes borrowed SeasonStats directly | P3 | optimized-storage-design | Sparse rows require an honest accessor seam; reject leaking/materializing a hidden clone cache. |
| C2 | 1,800 player IDs have multiple identity versions | P3 | cross_package_identities | Do not intern solely by ID; preserve distinct serialized identities. |
| C3 | Private map capacity, rich native reports and UI caches remain unmeasured | P3 | MISER-003 | Keep inventory task in progress; source coverage is not full runtime coverage. |

## teach: interpretation and learning

| ID | Finding | Severity | Section | Recommendation / disposition |
|---|---|---|---|---|
| T1 | Full catalog sweep retains its last eight windows, not all 75 | P2 resolved | evidence table | Explain lower final retained result and keep natural catalog order. |
| T2 | Capacity opportunity is not an achieved candidate result | P3 | EXP-003/004 specs | Keep candidate status planned and require paired end-to-end evidence. |
| T3 | Native inline layout differs from WASM boxed map rows | P3 | study; ownership map | Do not extrapolate native percentages to WASM or 250 MiB browser acceptance. |

## keeper: tracking and publication

| ID | Finding | Severity | Section | Recommendation / disposition |
|---|---|---|---|---|
| K1 | Consumer checkout contains unrelated user changes | P3 | source_inventory; pinned git dependencies | Use immutable git objects and pinned dependency checkout; consumer source untouched. |
| K2 | Source inventory includes tests/examples/cfg-disabled files | P3 | source inventory limits | Treat as source coverage only; no claim all reachable allocations measured. |
| K3 | Hosted CI billing blocker is unresolved | P3 | MISER-008; publication receipt | Retain local evidence; do not declare hosted adapter or Linux checks passed. |

## Synthesis

Six roles; 18 findings. Open P1: 0. Open P2: 0. Resolved P2: 7. P3 notes: 11.
Verdict: APPROVED for the bounded native inventory and proposed experiment designs;
consumer adoption remains unapproved and unimplemented.
Top finding: capacity and optional-field costs are real, but no optimized end-to-end
saving has yet been measured. Native/rich/WASM boundaries must survive the next experiment.
Consensus: layout and measurement require direct-construction capacity evidence;
safety and consumer require stronger parity before any migration.

Three amendments:
1. Corrected distinct-versus-raw bio count checks and tested last-row-wins behavior.
2. Tightened report provenance/layout validation and documented its attestation limits.
3. Split measured baseline from planned capacity/sparse-store candidates; retained
   rich-native/private-capacity gaps and versioned-identity constraints in tracking.

Validation: nine default Rust tests, four adapter tests, fmt and clippy with warnings
denied pass locally. All three 75-package reports pass strengthened validation;
immutable git inventory covers all nine crates. Runtime inventory checks actual
engine IDs/basic totals for every package. No consumer source modifications or
browser acceptance runs. Hosted Linux CI is not claimed passed.
