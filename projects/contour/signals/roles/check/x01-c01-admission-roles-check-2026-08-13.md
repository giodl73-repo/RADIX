---
skill: roles-check
topic: x01-c01-admission
date: 2026-08-13
roles_used: 7
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---

# X01 C01 Stage A admission — roles check

## Phase 1 — artifact identification

- **Artifact type:** source receipt, sealed observation-operator audit,
  replayable code, and provisional admission decision.
- **Artifacts:** C01 source manifest, Stage A audit CSV, admission receipt,
  public-evidence audit, replay tool, and two focused tests.
- **Domain signals:** archive custody, NetCDF/CF coordinates, ADCP geometry,
  quality flags, rotating-flow timescales, preregistration, and outcome sealing.
- **Excluded roles:** Quantum Foundations Skeptic, Dynamical Systems Physicist,
  Cross-System Vocabulary Editor, and Interdisciplinary Reader. Stage A makes
  no quantum, attractor, cross-vocabulary, or public-narrative claim.

## Phase 2 — role selection

| Role | Why selected |
|---|---|
| Source & Provenance Custodian | Sixteen external binary files were retrieved and locally hashed. |
| Geophysical Fluid Dynamicist | Depth, orientation, cadence, Coriolis period, and vertical kernel determine physical eligibility. |
| Observation Operator Steward | Signed depth, axis metadata, QC flags, and overlapping epochs directly alter the observable. |
| Statistical Falsification Auditor | Exclusions and repairs must be outcome-blind and frozen before ERA5 or velocity access. |
| Claim Ladder Editor | A viable operator pool is not a successful held-out consequence. |
| Dimensional & Numeracy Editor | Time, depth, angular frequency, and support thresholds must agree across code and receipts. |
| Future Maintainer | The external bytes are temporary, so replay paths and hashes must stand alone. |

## Phase 3 — role reviews

### Source & Provenance Custodian

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Every source row has event, deployment date, coordinates, direct URL, bytes, and SHA-256. | P3 | Source manifest | Preserve the DOI-level manifest hash and retrieval timestamp with the receipt. |
| 2 | SHA-256 values were generated from the local HTTPS retrieval, not published by PANGAEA. | P2, resolved | Admission receipt | Label them local retrieval hashes and do not imply archive-certified fixity. |
| 3 | The 75 kHz identity is supported by the file's persistent NERC identifier and manufacturer specification. | P3 | Websearch Claim 2 | Preserve 600/150 kHz as contradicted metadata so the correction remains auditable. |

### Geophysical Fluid Dynamicist

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | The selected cells are 93.44–106.44 m below sea level, within the frozen kernel. | P3 | Stage A CSV | Do not substitute shallower or deeper cells after the event manifest. |
| 2 | Two files only observe roughly 280–290 m and are correctly excluded rather than treated as equivalent depth. | P3 | Stage A counts | Preserve the no-kernel exit even if it removes strong forcing events later. |
| 3 | Stage A says nothing about wind coupling, stratification, tides, or a shared lake–ocean mechanism. | P3 | Remaining gate | Keep those questions for causal review after forcing admission and before unsealing. |

### Observation Operator Steward

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | The files' positive-down `DEPTH` metadata conflict with negative stored cells and standard readers mask them. | P2, resolved | Frozen repairs | Use only the header `cell_depth`, global positive-up convention, and deterministic absolute-depth mapping. |
| 2 | The 2021 north component carries an eastward standard name despite a northward comment. | P2, resolved | Axis exclusion | Exclude the file; do not repair an axis from prose under v1. |
| 3 | Cross-file overlaps could double-count forcing epochs. | P2, resolved | Overlap mask | End each file before the next file's first `TIME` value and hash the resulting event manifest later. |

### Statistical Falsification Auditor

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Depth, QC, overlap, and axis rules were set from non-velocity metadata before any target outcome access. | P3 | Outcome seal | Treat any later change as a new calibration version. |
| 2 | QC accepts only declared good/probably-good flags and retains bad-data exclusions even when support falls below threshold. | P3 | Frozen repairs | Apply the identical masks to events and both controls. |
| 3 | Eleven viable deployments do not guarantee eight complete matched event/control pairs. | P3 | Remaining gate | Keep full admission unconfirmed until the frozen ERA5 selector produces the hashed pair manifest. |

### Claim Ladder Editor

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | `PROCEED-STAGE-B` is an L2 operator decision, not an empirical transfer result. | P3 | Verdict | Retain `foundation-ready` and the L2 ceiling. |
| 2 | Correcting instrument metadata does not validate the near-inertial hypothesis. | P3 | Websearch Claim 2 | Keep custody corrections separate from physical outcomes. |
| 3 | No ocean–gas-giant conclusion follows from this Earth-only audit. | P3 | Contract nonclaim | Preserve the explicit planet-transfer exclusion. |

### Dimensional & Numeracy Editor

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Per-deployment `f`, `P_f`, cadence, and eight-period support agree with the frozen equations. | P3 | Stage A CSV | Continue using per-row latitude rather than the aggregate median. |
| 2 | The replay originally assumed days-since-1950 and `(DEPTH,TIME)` ordering without verification. | P2, resolved | Replay tool | Assert time units, monotonicity, dimension order, and shared east/north cell geometry before auditing. |
| 3 | The longest-support calculation uses coordinate duration, not sample count times cadence. | P3 | Replay tool | Preserve this definition so endpoints are not overcounted by one interval. |

### Future Maintainer

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | The receipt links source identity, derived audit, code, public evidence, hypothesis, and next gate. | P3 | Cross-links | Keep these paths together in future contract revisions. |
| 2 | The replay initially relied on manifest ordering without testing it. | P2, resolved | Replay tool | Reject a manifest not ordered by first `TIME` coordinate. |
| 3 | Downloaded NetCDF files need not be committed because URLs, bytes, hashes, code, and derived receipts are retained. | P3 | Reproduction | Delete the verified temporary directory after the full test run and report that deletion. |

## Phase 4 — synthesis

Roles reviewed: 7

P1 blockers: 0 | P2 issues: 7 resolved | P3 notes: 14

Verdict: APPROVED-WITH-CONDITIONS

Top finding: The archive's signed depth coordinate is internally inconsistent;
the only admissible v1 repair is the now-frozen positive-up `cell_depth`
mapping, not a later outcome-informed depth substitution.

Cross-role consensus: The 11-file Stage A pool is reproducible and suitably
conservative, but it remains only an operator pool. ERA5 matched-pair admission
and every velocity consequence remain pending.

## Phase 5 — amendments

1. **Applied:** labeled all hashes as local retrieval hashes and added the DOI
   manifest hash, byte total, and UTC retrieval interval.
2. **Applied:** froze the signed-depth repair, next-file-start overlap mask,
   strict 2021 axis exclusion, and QC 1/2 semantics in both prose and code.
3. **Applied:** hardened replay assertions for time units, monotonicity,
   dimensions, east/north cell geometry, below-sea-level target, and manifest
   ordering; added focused tests and byte-for-byte receipt replay.

No P1 or unresolved P2 remains. Stage A is approved for internal use with an
L2 ceiling and the next action limited to outcome-blind ERA5 forcing admission.
