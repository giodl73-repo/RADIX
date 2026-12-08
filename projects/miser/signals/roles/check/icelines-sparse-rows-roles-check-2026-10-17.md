---
skill: roles-check
topic: icelines-sparse-rows
date: 2026-10-17
roles_used: 6
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# EXP-004 private native prototype review

Artifact: adapters/icelines/src/sparse.rs, EXP-004 spec, raw 30-sample report,
evidence/EXP-004.md, custody manifest, tracker and pulse 07. Review scope is a
native lab experiment, not production migration approval. Six repository role
lenses were applied by one agent; these are not independent reviewers.

Selection: layout for representation/capacity; measure for process boundaries;
safety for slots/full-field semantics; consumer for the borrowed API seam; teach
for bounded interpretation; keeper for provenance/status/CI.

| ID / role | Finding | Severity / state | Reference | Remedy / remaining condition |
|---|---|---|---|---|
| L1 layout | Row stride alone omits index, buffers and growth slack | P2 resolved | sparse.rs Store/build; EXP-004 boundary | Both arms own equal-capacity key HashMaps; allocator includes complete owned heap; table capacity reported |
| L2 layout | Dense occupancy reverses the saving | P3 retained | raw dense-stress samples | Preserve +23.01% regression; no universal sparse-store recommendation |
| L3 layout | Table owner metadata is separate from heap vectors | P3 documented | table_owner_bytes / EXP-004 | Explicit 192-byte stack metadata; do not call allocation sum complete object/process memory |
| M1 measure | Source and order need reproducible observations | P2 resolved | raw report + custody | Clean 58584e8 revision, pinned corpus/lock, 30 fresh-child AB/BA samples |
| M2 measure | A conversion result could hide the still-live baseline | P2 resolved | child / validate | Retain both indexed owners; checker requires exact sum of paired retained allocations |
| M3 measure | Rich-query median rises and samples are noisy | P3 retained | EXP-004 timing table | Preserve all timing ranges and approximately 25% median increase; no general timing conclusion |
| S1 safety | Hand mapping could silently omit future fields | P2 resolved | representation macro | Exhaustive SeasonStats destructuring; shared full-field view/materialization; all-row equality and JSON parity |
| S2 safety | Slot wrapping and key collisions need explicit rejection | P2 resolved | next_slot / build / tests | Checked u32 conversion before insertion, private slots, overflow/duplicate/missing-key tests |
| S3 safety | All-fields stress data violates hockey occupancy assumptions | P3 documented | enrich / EXP-004 | Label synthetic unrealistic stress; never claim legal-domain or loader validation |
| C1 consumer | Sparse view cannot return current &SeasonStats API | P3 adoption gate | View / adapter README | Design accessor compatibility seam; no current consumer modifications |
| C2 consumer | Row-store lookup parity is weaker than repository parity | P3 adoption gate | check_rows / scope | Do not infer identity/roster/update/engine export/revision equivalence; test actual consumers later |
| C3 consumer | Cloned buffers standardize away builder spare capacity | P3 documented | Inline/Sparse build | Label both arms standardized private stores; do not compare percentage to production repository |
| T1 teach | Real base savings could be mistaken for browser savings | P2 resolved | EXP-004 results/next gate | Name requested-allocation resource and indexed-store denominator; WASM/browser unmeasured |
| T2 teach | Rich synthetic fields are not fetched report coverage | P3 documented | occupancy descriptions | Keep actual-rich-loader gate open in MISER-010 |
| T3 teach | Materializing full rows can consume the benefit | P3 documented | materialization / EXP-004 | Report added owned-row bytes; no hidden full-row clone cache |
| K1 keeper | Measured experiment is not completed adoption | P3 tracked | tracker MISER-010 / spec | Experiment measured; task stays in-progress with API/native-rich/WASM conditions |
| K2 keeper | Public CI and private CI have different outcomes | P3 tracked | PR110 snapshot / MISER-008 | PR110 29 successful + 1 skipped; private MISER billing still separate |
| K3 keeper | Raw negative evidence must survive later tuning | P3 tracked | exp004-sparse-windows-001.json / custody | Keep immutable report and hashes; any new candidate uses a new output path |

Roles reviewed: 6. P1: 0. P2: 6 resolved, 0 open. P3: 12 documented,
retained or tracked. Verdict: APPROVED-WITH-CONDITIONS for this bounded native lab
prototype. Top finding: sparse storage wins for base occupancy but is neither
universally smaller nor a drop-in borrowed-API replacement. Layout and consumer
agree density/API cost must be established before adoption; measurement and teach
agree the production/browser implication remains unproven.

Three amendments incorporated:
1. Count complete lookup stores and enforce both-owner conversion allocation totals.
2. Retain dense memory and rich-query regressions alongside the base saving.
3. State the &SeasonStats compatibility seam, synthetic enrichment and whole-browser
   limitation in the adapter commands, evidence, pulse and tracked next work.

Validation: nine root tests, ten adapter tests, both fmt/Clippy checks, strict raw
report validation and repository reference/tracker checks pass. This panel is not
hosted CI, physical Android evidence, production API or resource-budget acceptance.
