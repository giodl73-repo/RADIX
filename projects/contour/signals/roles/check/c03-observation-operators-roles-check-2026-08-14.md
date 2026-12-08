---
skill: roles-check
topic: c03-observation-operators
date: 2026-08-14
roles_used: 8
p1_count: 0
verdict: APPROVED
---

# C03 observation operators — roles check

## Phase 1 — artifact identification

**Artifact:** `concepts/C03-OBSERVATION-OPERATORS.md`, the observation-chain
SVG, the controlled Gaussian-kernel sensitivity test, and the literature map.

**Type:** research-module orientation, operator specification, analytic design
test, and explanatory visual.

**Domain signals:** sensors, remote sensing, inverse problems, data
assimilation, sampling, uncertainty, rotating fluids, retrievals, gridding,
selection, and display.

## Phase 2 — selected roles

| Role | Selection reason |
|---|---|
| Source & Provenance Custodian | The module combines 20 sources and corrects one upstream citation record. |
| Observation Operator Steward | Accountable C-module owner and primary lens for state-to-data separation. |
| Statistical Falsification Auditor | Operator perturbation creates a large search space requiring frozen scores and nulls. |
| Geophysical Fluid Dynamicist | The opening examples span rivers, lakes, oceans, Jupiter, and Saturn. |
| Dimensional & Numeracy Editor | The analytic blur test must be normalized and dimensionally coherent. |
| Claim Ladder Editor | An operator contract must not be mistaken for empirical feature validation. |
| Cross-System Vocabulary Editor | Measurement, retrieval, analysis, resolution, and error require operational separation. |
| Interdisciplinary Reader | The chain and stopping point must remain readable without specialist product lore. |

## Phase 3 — role findings

### Source & Provenance Custodian

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | All 20 sources include complete authorship, year, venue, and stable DOI/source metadata. | P3 | Literature map | Retain the source table and recovery notes. |
| 2 | The earlier C02 Rodgers record named the wrong publisher/DOI. | P2 | Cross-module source | Correct C02 to World Scientific and DOI `10.1142/3171`. **Resolved.** |
| 3 | No empirical product is admitted or represented as validated by this orientation. | P3 | Evidence ceiling | Preserve dataset-level version/license custody as a later gate. |

### Observation Operator Steward

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | `epsilon` could double-count errors already modeled inside composite `H_phi`. | P2 | Baseline | Define it as residual contributions only. **Resolved.** |
| 2 | State, signal, sensor, calibration, retrieval, processing, selection, and display are explicitly separated. | P3 | Forward chain | Make the 15-field contract mandatory at dataset intake. |
| 3 | Direct, calibrated, retrieved, gridded, assimilated, and derived product semantics remain distinct. | P3 | Product vocabulary | Preserve mission-specific level names rather than universalizing them. |

### Statistical Falsification Auditor

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | The proposed PSF, sampling, mask, prior, mapping, and display perturbations create multiplicity. | P2 | Validation queue | Freeze perturbation grid and score before target inspection. **Resolved.** |
| 2 | The analytic example is a controlled derivation, not a fitted target result. | P3 | Sensitivity test | Retain it as an L2 baseline/null component. |
| 3 | Later operator-aware nulls and inference are correctly assigned to M01 and M03. | P3 | Scope | Preserve design/inference separation. |

### Geophysical Fluid Dynamicist

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Tracer motion, geostrophic inference, cloud tracking, and deep-flow inversion are not called direct velocity measurements. | P3 | Rotating-fluid table | Retain native signal and omitted-motion fields. |
| 2 | Compatible kernels do not establish matched rotation, stratification, forcing, or mechanism. | P3 | Harmonization rules | Carry regime gates from X01 into every empirical comparison. |
| 3 | The operator table needs actual versioned products before supporting an ocean–planet result. | P3 | Research queue | Defer product selection and custody without reopening Sicily. |

### Dimensional & Numeracy Editor

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | The Gaussian formula needs units and normalized-kernel assumptions stated. | P2 | Analytic sensitivity | Name amplitude units, length units, and normalized PSF. **Resolved.** |
| 2 | Integrated area is invariant only for a linear normalized convolution with complete support. | P2 | Test ledger | Restrict the invariant claim. **Resolved.** |
| 3 | Width and amplitude formulas are dimensionally coherent and reduce correctly at `sigma_h=0`. | P3 | Analytic sensitivity | Retain this boundary check. |

### Claim Ladder Editor

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | The analytic test proves a kernel-dependent width/peak result, not that a real feature is artificial. | P3 | Evidence ceiling | Keep the L2 wording and explicit non-Gaussian limitation. |
| 2 | `survey-ready` must not imply dataset-specific operator closure or empirical sensitivity. | P2 | Orientation decision | Name those later gates explicitly. **Resolved.** |
| 3 | Harmonized morphology remains below prediction and mechanism. | P3 | Deliberately deferred | Preserve the stopping point. |

### Cross-System Vocabulary Editor

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | “Resolution” is decomposed into spatial, temporal, spectral, angular, and vertical response rather than one pixel-size number. | P3 | Contract | Retain separate support fields. |
| 2 | “Error” and “uncertainty” could be conflated without component names and covariance. | P3 | Error theme | Preserve instrument/operator/representation/preprocessing distinctions. |
| 3 | “Direct measurement” remains relative to the measurand rather than synonymous with physical truth. | P3 | Product vocabulary | Keep measurand-first language. |

### Interdisciplinary Reader

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | The six-stage visual makes the chain independently understandable. | P3 | Figure | Retain stage numbers and equations. |
| 2 | The first render had overlapping uncertainty-panel labels. | P2 | Figure | Reflow the panel into three readable columns. **Resolved.** |
| 3 | The controlled blur example gives a concrete reason the operator matters without requiring a mission-specific tutorial. | P3 | Sensitivity test | Keep it before the larger research queue. |

## Phase 4 — synthesis

Roles reviewed: 8

P1 blockers: 0 | P2 issues: 7 | P3 notes: 17

**Verdict: APPROVED**

All seven P2 findings were amended in the module, visual, source map, or
cross-module citation. No unresolved P1/P2 remains; P3 actions are retained in
the C03 queue, X01 regime gate, product custody, M01, or M03.

**Top finding:** A common grid is not a common observation. Comparability
requires compatible support and signal semantics or explicit forward modeling.

**Cross-role consensus:** Operator specification and empirical inference must
remain separate, and every sensitivity search must reproduce its own selection
flexibility.

## Phase 5 — amendments applied

1. Clarified residual-error accounting, dimensional assumptions, normalized
   convolution, and the limited integrated-area invariant.
2. Required prospective freezing of perturbations/scores and named the later
   product-custody and empirical-inference gates.
3. Corrected the Rodgers source record and reflowed the visual uncertainty
   panel for native-resolution readability.

