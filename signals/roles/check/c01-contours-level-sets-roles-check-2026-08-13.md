---
skill: roles-check
topic: c01-contours-level-sets
date: 2026-08-13
roles_used: 8
p1_count: 0
verdict: APPROVED
---

# C01 contours and level sets — roles check

## Phase 1 — artifact identification

**Artifact:** `concepts/C01-CONTOURS-AND-LEVEL-SETS.md`, its explanatory SVG,
and its standard-depth literature map.

**Type:** research-module orientation and visual explanation.

**Domain signals:** scalar-field mathematics, computational topology,
geophysical fluid dynamics, observation operators, uncertainty, cross-system
comparison, provenance, and evidence-level control.

## Phase 2 — selected roles

| Role | Selection reason |
|---|---|
| Source & Provenance Custodian | The module relies on a 20-source cross-field literature map. |
| Dynamical Systems Physicist | It distinguishes plotted contours from invariant and material structures. |
| Geophysical Fluid Dynamicist | Its opening example separates water masses, currents, fronts, eddies, waves, and tracers. |
| Observation Operator Steward | Sampling, retrieval, interpolation, filtering, and display are central claims. |
| Statistical Falsification Auditor | Threshold, diagnostic, and display flexibility can generate apparent objects. |
| Claim Ladder Editor | The module must remain formal/descriptive rather than mechanistic. |
| Cross-System Vocabulary Editor | The central task is preventing one shared word from hiding different objects. |
| Interdisciplinary Reader | The orientation must stand alone without RESONANCE or conversation context. |

The quantum-specific, dimensional-numeracy, and future-maintainer lenses were
not selected as separate reviewers: the artifact makes no quantum-mechanism
claim, its one dimensional check is explicit, and pulse/registry receipts cover
resumability. Their relevant concerns remain represented by the selected roles.

## Phase 3 — role findings

### Source & Provenance Custodian

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | The literature map identifies authors, venue, year, DOI, claim, and evidentiary role for all 20 sources. | P3 | Literature basis | Retain the map as the source surface. |
| 2 | Primary peer-reviewed methods and reviews dominate; no promotional source is used as evidence. | P3 | Literature map | Preserve the L2 ceiling and direct DOI links. |
| 3 | The SVG is a new explanatory synthesis, not represented as a migrated or observed scientific image. | P3 | Figure | Keep it adjacent to the definitions it illustrates. |

### Dynamical Systems Physicist

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | The draft correctly says a level set alone establishes neither invariance nor transport. | P3 | Baseline; terminology | Retain the explicit materiality field. |
| 2 | Topology across thresholds could be mistaken for persistence through physical time. | P2 | Topology across levels | Add an explicit distinction requiring an evolution law and trajectories. **Resolved.** |
| 3 | Separatrix and barrier are operationally separated from generic contours. | P3 | Terminology map | Preserve the state-space and permeability qualifications. |

### Geophysical Fluid Dynamicist

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Current, tracer motion, wave phase, front, water mass, and eddy are not collapsed into one fluid object. | P3 | Opening worked example | Retain this as the entry example. |
| 2 | The cross-system atlas might be read as a regime-level transfer despite being representational. | P2 | Cross-system atlas | State that governing balances and regime controls are still required. **Resolved.** |
| 3 | A water mass is correctly treated as potentially multivariate and historical rather than one isotherm. | P3 | Opening worked example | Route multivariate generalization to later modules. |

### Observation Operator Steward

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | `y=H(x)+noise` risks implying that every operator is linear with simple additive noise. | P2 | Eight main themes | Mark the equation schematic and allow nonlinear/stochastic operators. **Resolved.** |
| 2 | The anatomy card asks for sensor, retrieval, interpolation, filter, and threshold. | P3 | Contour anatomy card | Make this contract mandatory in later examples. |
| 3 | Direct, inferred, mapped, and display-space quantities are not fully cataloged per example yet. | P3 | Cross-system atlas | Defer per-dataset operator cards to C03. |

### Statistical Falsification Auditor

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Threshold and diagnostic choice are exposed as researcher degrees of freedom. | P3 | Eight themes | Carry them into future nulls and search manifests. |
| 2 | The proposed perturbation tests vary level, resolution, interpolation, filter, and kernel. | P3 | Candidate validations | Freeze these choices before inspecting target outcomes. |
| 3 | The module makes no significance, accuracy, universality, or prediction claim. | P3 | Evidence ceiling | Keep promotion at `survey-ready`, not validated. |

### Claim Ladder Editor

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Claims stay at L2 definitions and interpretive controls. | P3 | Evidence ceiling | Retain the explicit ceiling. |
| 2 | “Object,” “barrier,” and “mechanism” are consistently framed as conclusions requiring later evidence. | P3 | Scope; terminology | Preserve these stop conditions. |
| 3 | Promotion language must not imply that the candidate validations have run. | P2 | Orientation decision | Use `survey-ready` and say what remains unvalidated. **Resolved.** |

### Cross-System Vocabulary Editor

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | Contour, level set, edge, front, interface, boundary, separatrix, barrier, and object receive distinct meanings. | P3 | Terminology map | Use these definitions throughout the program. |
| 2 | “Current” remains a vector/transport description rather than a synonym for a contour-bounded body. | P3 | Opening worked example | Preserve the paired fluid-native language. |
| 3 | Topological and temporal persistence need separate names. | P2 | Counterexamples | Add the explicit time-persistence warning. **Resolved.** |

### Interdisciplinary Reader

| # | Finding | Severity | Section | Recommendation |
|---:|---|---|---|---|
| 1 | The plain-language question and conventional equations make the module independently readable. | P3 | Opening | Retain both rather than beginning with specialist terminology. |
| 2 | The six-description ocean table explains why familiar visual labels overlap without becoming identical. | P3 | Opening worked example | Keep it before the wider atlas. |
| 3 | The local uncertainty equation needs its approximation boundary stated immediately. | P2 | Contour anatomy card | Label it first-order and incomplete near critical points. **Resolved.** |

## Phase 4 — synthesis

Roles reviewed: 8
P1 blockers: 0 | P2 issues: 6 | P3 notes: 18

**Verdict: APPROVED**

All six P2 findings were amended in the reviewed artifact. No unresolved P1 or
P2 remains; every P3 is retained or assigned to a named later module/action.

**Top finding:** A contour becomes scientifically interpretable only when its
scalar, level, domain, observation operator, and uncertainty are declared; it
still does not become a material or dynamical object without temporal tests.

**Cross-role consensus:** The module must separate stability across thresholds
from persistence through time and shared representation from shared mechanism.

## Phase 5 — amendments applied

1. Expanded the schematic observation model to allow nonlinear and stochastic
   operators and named retrieval/display steps.
2. Added explicit limits on the local positional-error approximation and on
   interpreting topological persistence as temporal persistence.
3. Added a regime-transfer warning and promoted C01 only to `survey-ready`,
   leaving universal diagnostics and the Sicily experiment untouched.
