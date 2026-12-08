---
skill: roles-check
topic: miser-foundation
date: 2026-10-17
roles_used: [layout, measure, safety, consumer, teach, keeper]
p1_count: 0
verdict: APPROVED
---

# MISER foundation review

Artifact: Rust lab, experiment specs, doctrine, tracker, native raw results, and
repo scaffold. One agent applied all six local lenses; this is not independent
multi-reviewer attestation. Reviewed the e392748/fa5ed21 source foundation plus
checker failure tests and documentation amendments in the publication changeset.

Selected all roles: layout for representation cost, measure for counters/provenance,
safety for parity and unsafe forwarding, consumer for adoption boundaries, teach
for interpretation, keeper for tracking and reproducibility.

## Layout reviewer

| ID | Finding | Severity | Section | Recommendation / disposition |
|---|---|---|---|---|
| L1 | Large optional arrays increase every inline row to 312 bytes on this target | P3 | src/lib.rs; evidence | Measured separately; compact rows are 16 bytes with present payload buffers. Retain target specificity. |
| L2 | Dense occupancy erases most savings (2.56% remains) | P3 | evidence/README.md | Dense and absent controls retained; do not generalize sparse percentage. Addressed. |
| L3 | Direct construction does not measure migration coexistence | P2 resolved | docs/MEASUREMENT.md | Added explicit exclusion and consumer conversion-peak gate. |

## Measurement reviewer

| ID | Finding | Severity | Section | Recommendation / disposition |
|---|---|---|---|---|
| M1 | Requested-byte peak excludes allocator metadata and realloc internal copies | P2 resolved | src/allocator.rs; docs/MEASUREMENT.md | Named metric and limitation explicitly; no RSS/browser claim. |
| M2 | Timings are very short and lack CPU isolation | P3 | raw reports | Preserve raw samples; describe timing as exploratory and avoid statistical speedup claims. Addressed. |
| M3 | A schema validator cannot attest counters or binary provenance | P3 | src/main.rs; docs/MEASUREMENT.md | State source revision and dirty status; document validation limits. Addressed. |

## Safety reviewer

| ID | Finding | Severity | Section | Recommendation / disposition |
|---|---|---|---|---|
| S1 | Digest alone could conceal semantic loss | P2 resolved | src/lib.rs; src/main.rs | Added per-field parity grid and validator row comparisons; missing versus zero test. |
| S2 | Happy-path checks would miss tracker drift and invalid references | P2 resolved | src/repository.rs tests | Added malformed schema, status, duplicate, traversal, drift rejection; Unix escaped-symlink case runs in CI. |
| S3 | Unsafe forwarding needs narrow scope and stated limits | P3 | src/allocator.rs | Binary-only System wrapper with safety comments and allocation-free counters; fresh-process buffer calibration passes. Realloc failure injection is not covered and is future instrumentation work. |

## Consumer reviewer

| ID | Finding | Severity | Section | Recommendation / disposition |
|---|---|---|---|---|
| C1 | Synthetic shape is not an IceLines corpus | P2 resolved | docs/ICELINES-STUDY.md | Real corpus adapter and full-crate inventory remain planned MISER-003, not claimed complete. |
| C2 | API/serialization/history parity is broader than generator equality | P3 | MISER-EXP-002 | Consumer gates name these separately; MISER-004 remains planned. |
| C3 | Native storage reduction cannot certify 250 MiB browser acceptance | P2 resolved | CONTEXT; study; evidence | Preserve unchanged browser criterion and independent WASM/browser measurements; Android remains deferred. |

## Learning editor

| ID | Finding | Severity | Section | Recommendation / disposition |
|---|---|---|---|---|
| T1 | Beginners may confuse size_of and owned heap cost | P3 | design/PITFALLS.md | Explicit pointee/capacity warning and actual counter calibration; addressed. |
| T2 | A win-only lesson would hide allocation tradeoffs | P3 | evidence/README.md | Published one-versus-three allocation counts and dense control alongside byte savings. Addressed. |
| T3 | Commands must identify occupancy and empty cases | P3 | README; evidence | Runnable commands and 0/1 occupancy semantics provided. Addressed. |

## Evidence and maintenance reviewer

| ID | Finding | Severity | Section | Recommendation / disposition |
|---|---|---|---|---|
| K1 | Generated Markdown can drift across Windows/Linux line endings | P2 resolved | .gitattributes; tracker | Enforced LF and deterministic renderer with drift rejection. |
| K2 | Standalone repository is not automatically portfolio-integrated | P2 resolved | docs/PORTFOLIO-INTAKE.md | Explicit proposed intake and MISER-006 issue; no parent snapshot claim. |
| K3 | Private Rust repo needs an explicit Pages/access boundary | P3 | CONTEXT.md | Recorded owner/review trigger, native measurement limitations, and MISER-007 portable-explorer follow-up. Addressed. |

## Synthesis

Roles reviewed: 6. Findings: 18. Open P1: 0. Open P2: 0. P2 resolved: 8.
P3 notes: 10, addressed by explicit limits or tracked future work.
Verdict: APPROVED for private lab foundation; consumer adoption is not approved.
Top finding: the 87.18% sparse native requested-byte reduction is real only for
this synthetic shape, not evidence of IceLines or browser acceptance.
Consensus: measurement and consumer lenses require separate resource budgets;
layout and learning lenses require density controls and allocation tradeoffs.

Three amendments applied:
1. Added field-level parity, allocator calibration, and negative checker tests.
2. Added raw sparse/dense/absent/empty reports and bounded metric/timing interpretation.
3. Added portfolio intake, private Pages exception, wave/pulse/skills and explicit backlog.

Validation: 9 Rust tests pass locally; fmt and clippy -D warnings pass; repository
check and all four report validations pass; canonical ROLES checker accepts panel.
Linux-hosted CI remains a separate publication verification step.
