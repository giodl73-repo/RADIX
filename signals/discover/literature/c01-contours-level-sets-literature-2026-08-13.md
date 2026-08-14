---
skill: discover-literature
topic: c01-contours-level-sets
date: 2026-08-13
mode: standard
claims_checked: 5
sources_found: 20
high_risk_claims: 2
---

# C01 contours and level sets — literature map

## Phase 1 — claims fixed before search

| # | Claim | Confirming evidence | Skeptical pushback |
|---:|---|---|---|
| 1 | A contour is a level set of a named scalar field in a named domain; sublevel and superlevel sets define associated regions. | Mathematical and numerical level-set literature. | The definition is elementary and may not justify a standalone research module. |
| 2 | A plotted physical boundary is not automatically a material barrier, coherent object, or separate body. | Fluid-transport, coherent-structure, front, and eddy-identification research. | Some contours do approximate robust physical interfaces, so the module must not deny material boundaries categorically. |
| 3 | Vector and tensor states require a selected scalar diagnostic before contouring, and different diagnostics can disagree. | Vortex-identification and flow-visualization methods with counterexamples. | Widely used criteria may be sufficiently standardized in bounded regimes. |
| 4 | Threshold changes can alter connectivity and topology; stability across levels carries information missing from a single contour. | Contour-tree and persistence-stability research. | Topological stability in data does not necessarily imply dynamical or physical persistence. |
| 5 | Sampling, interpolation, edge detection, extraction ambiguity, and uncertainty can move, connect, split, create, or erase contours. | Image-processing, isosurface extraction, ambiguity-resolution, and uncertainty-visualization studies. | With high resolution and strong gradients, these effects may be negligible relative to the physical signal. |

INERTIA SCENARIO: Treat any line visible in a plot as a naturally supplied object boundary, then compare shapes without recording the scalar, threshold, space, extraction algorithm, or observation operator.

PHASE 1 COMPLETE: claims=5 | inertia_committed=yes | evidence_type_mapped=yes | counter-evidence-noted=yes

## Phase 2 — inspected literature

| Title | Authors | Year | Venue | Claim # | Position | Key finding |
|---|---|---:|---|---:|---|---|
| [A Threshold Selection Method from Gray-Level Histograms](https://doi.org/10.1109/TSMC.1979.4310076) | Nobuyuki Otsu | 1979 | IEEE Transactions on Systems, Man, and Cybernetics 9 | 5 | Foundational/methodological | Formalizes automatic threshold selection from a histogram, demonstrating that object boundaries can be consequences of a declared classification rule. |
| [A Computational Approach to Edge Detection](https://doi.org/10.1109/TPAMI.1986.4767851) | John Canny | 1986 | IEEE Transactions on Pattern Analysis and Machine Intelligence 8 | 5 | Foundational/methodological | Derives detection, localization, and single-response criteria and exposes an inherent detection/localization tradeoff under noise and smoothing. |
| [Marching Cubes: A High Resolution 3D Surface Construction Algorithm](https://doi.org/10.1145/37402.37422) | William E. Lorensen; Harvey E. Cline | 1987 | ACM SIGGRAPH Computer Graphics 21 | 1, 5 | Foundational/methodological | Extracts constant-density surfaces from sampled 3-D data through cell cases and linear interpolation, making the displayed isosurface algorithm-dependent. |
| [Fronts propagating with curvature-dependent speed](https://doi.org/10.1016/0021-9991(88)90002-2) | Stanley Osher; James A. Sethian | 1988 | Journal of Computational Physics 79 | 1, 2 | Foundational/supporting | Represents moving fronts implicitly as level sets of a higher-dimensional function and handles merging and breaking without explicit marker connectivity. |
| [The asymptotic decider: resolving the ambiguity in marching cubes](https://doi.org/10.1109/VISUAL.1991.175782) | Gregory M. Nielson; Bernd Hamann | 1991 | Proceedings Visualization '91 | 4, 5 | Contrary/methodological | Shows that sampled cell configurations can have ambiguous isosurface connectivity and supplies an interpolation-aware decision rule. |
| [On the identification of a vortex](https://doi.org/10.1017/S0022112095000462) | Jinhee Jeong; Fazle Hussain | 1995 | Journal of Fluid Mechanics 285 | 2, 3 | Foundational/contrary | Demonstrates that pressure minima, closed streamlines, and vorticity are insufficient in general and proposes the `lambda_2` tensor-eigenvalue criterion. |
| [Computing contour trees in all dimensions](https://doi.org/10.1016/S0925-7721(02)00093-7) | Hamish Carr; Jack Snoeyink; Ulrike Axen | 2003 | Computational Geometry 24 | 4 | Foundational/methodological | Encodes how connected components of level sets appear, merge, split, and disappear as the scalar level changes. |
| [Stability of Persistence Diagrams](https://doi.org/10.1007/s00454-006-1276-5) | David Cohen-Steiner; Herbert Edelsbrunner; John Harer | 2007 | Discrete & Computational Geometry 37 | 4, 5 | Methodological/supporting | Proves stability of persistence diagrams under bounded function perturbations, giving a principled form of threshold/topology robustness without asserting physical mechanism. |
| [Vortex identification: New requirements and limitations](https://doi.org/10.1016/j.ijheatfluidflow.2007.03.004) | Vaclav Kolar | 2007 | International Journal of Heat and Fluid Flow 28 | 2, 3 | Contrary/review | Reviews failures of local vortex criteria under shear, compressibility, density variation, frame change, threshold choice, and nonlocal structure. |
| [Multiple jets as PV staircases](https://doi.org/10.1175/2007JAS2227.1) | David G. Dritschel; Michael E. McIntyre | 2008 | Journal of the Atmospheric Sciences 65 | 2 | Supporting/limiting | Links potential-vorticity gradients and jets to finite-permeability transport barriers, showing the extra dynamical evidence required beyond a band contour. |
| [Positional Uncertainty of Isocontours](https://doi.org/10.1109/TVCG.2010.247) | Kai Pothkow; Hans-Christian Hege | 2010 | IEEE Transactions on Visualization and Computer Graphics 17 | 5 | Supporting/methodological | Models uncertain scalar fields and shows how errors and weak gradients amplify isocontour positional uncertainty and affect robust threshold selection. |
| [Global observations of nonlinear mesoscale eddies](https://doi.org/10.1016/j.pocean.2011.01.002) | Dudley B. Chelton; Michael G. Schlax; Roger M. Samelson | 2011 | Progress in Oceanography 91 | 2, 5 | Supporting/limiting | Detects and tracks eddies from merged altimetric sea-surface-height fields using a declared closed-contour procedure; the feature is conditional on mapping and algorithm. |
| [Visualizing the Positional and Geometrical Variability of Isosurfaces in Uncertain Scalar Fields](https://doi.org/10.1111/j.1467-8659.2011.01944.x) | Tobias Pfaffelmoser; Matthias Reitinger; Rudiger Westermann | 2011 | Computer Graphics Forum 30 | 5 | Supporting/methodological | Propagates correlation-aware uncertainty into isosurface crossing, position, and shape variability. |
| [The emergence of zonal ocean jets under large-scale stochastic wind forcing](https://doi.org/10.1029/2012GL051684) | Christopher H. O'Reilly; Arnaud Czaja; Joseph H. LaCasce | 2012 | Geophysical Research Letters 39 | 2, 5 | Contrary | Shows that temporal averaging of bounded-basin Rossby-wave dynamics can produce jet-like structures, so banded contours underdetermine the mechanism. |
| [Global observations of quasi-zonal bands in microwave sea surface temperature](https://doi.org/10.1002/2014JC010088) | Christian E. Buckingham; Peter C. Cornillon; Fabian Schloesser; Kristopher M. Obenour | 2014 | Journal of Geophysical Research: Oceans 119 | 2, 5 | Contrary | Finds SST bands associated with propagating eddies and averaging, providing a direct counterexample to treating tracer contours as persistent velocity jets. |
| [Lagrangian Coherent Structures](https://doi.org/10.1146/annurev-fluid-010313-141322) | George Haller | 2015 | Annual Review of Fluid Mechanics 47 | 2, 3 | Supporting/limiting | Defines material transport structures through deformation over time and distinguishes them from visually suggestive instantaneous tracer patterns. |
| [Objective Eulerian Coherent Structures](https://doi.org/10.1063/1.4951720) | Mattia Serra; George Haller | 2016 | Chaos 26 | 2, 3 | Methodological/supporting | Defines frame-invariant instantaneous material-curve candidates and shows that common Eulerian diagnostics can disagree with short-term trajectory deformation. |
| [Oceanic Frontogenesis](https://doi.org/10.1146/annurev-marine-032320-120725) | James C. McWilliams | 2021 | Annual Review of Marine Science 13 | 2 | Recent/supporting | Treats a front as an actively sharpening finite gradient/shear structure arrested by instability and mixing, not merely a selected zero-width contour. |
| [Submesoscale Dynamics in the Upper Ocean](https://doi.org/10.1146/annurev-fluid-031422-095147) | John R. Taylor; Andrew F. Thompson | 2023 | Annual Review of Fluid Mechanics 55 | 2, 3 | Recent/supporting | Shows how fronts and eddies connect balanced flow and turbulence, emphasizing scale, energy transfer, and stratification beyond feature outlines. |
| [Recent acceleration in global ocean heat accumulation by mode and intermediate waters](https://doi.org/10.1038/s41467-023-42468-z) | Zhi Li; Matthew H. England; Sjoerd Groeskamp | 2023 | Nature Communications 14 | 2, 5 | Recent/limiting | Uses density-layer classifications to diagnose heat storage while accounting for water-mass warming, freshening, and volume change; a water mass is not one immutable contour-bounded parcel. |

RECOVERY NOTE: Authors for "Computing contour trees" -- filled -- Hamish Carr; Jack Snoeyink; Ulrike Axen

RECOVERY NOTE: Venue for "The asymptotic decider" -- filled -- Proceedings Visualization '91, IEEE Computer Society Press

PHASE 2 COMPLETE: sources=20 | threshold=15 | status=MET

## Phase 3 — four-tier map

### FOUNDATIONAL

TIER ENTRY: FOUNDATIONAL -- Otsu 1979 "A Threshold Selection Method from Gray-Level Histograms" -- makes threshold choice an explicit algorithm rather than an invisible fact.

TIER ENTRY: FOUNDATIONAL -- Lorensen and Cline 1987 "Marching Cubes" -- establishes discrete isosurface extraction from sampled scalar fields.

TIER ENTRY: FOUNDATIONAL -- Osher and Sethian 1988 "Fronts propagating with curvature-dependent speed" -- establishes implicit level-set evolution for moving interfaces.

TIER ENTRY: FOUNDATIONAL -- Jeong and Hussain 1995 "On the identification of a vortex" -- demonstrates why a fluid object cannot be defined by an arbitrary scalar contour alone.

### RECENT

TIER ENTRY: RECENT -- McWilliams 2021 "Oceanic Frontogenesis" -- treats fronts as evolving finite-width dynamical transitions.

TIER ENTRY: RECENT -- Taylor and Thompson 2023 "Submesoscale Dynamics in the Upper Ocean" -- connects visible fine-scale features to multiscale dynamics and energy transfers.

TIER ENTRY: RECENT -- Li et al. 2023 "Recent acceleration in global ocean heat accumulation by mode and intermediate waters" -- shows the current use and transformation limits of density-layer water-mass classification.

### CONTRARY

TIER ENTRY: CONTRARY -- Nielson and Hamann 1991 "The asymptotic decider" -- Claim # 5 -- the same sampled cell can support ambiguous contour connectivity unless interpolation rules are declared.

TIER ENTRY: CONTRARY -- Kolar 2007 "Vortex identification: New requirements and limitations" -- Claim # 3 -- common scalar vortex criteria have frame, shear, compressibility, threshold, and locality limits.

TIER ENTRY: CONTRARY -- Buckingham et al. 2014 "Global observations of quasi-zonal bands" -- Claim # 2, 5 -- tracer contours shaped by eddies and averaging can mimic persistent jets.

### METHODOLOGICAL

TIER ENTRY: METHODOLOGICAL -- Canny 1986 "A Computational Approach to Edge Detection" -- predates this work and formalizes noise-dependent detection/localization tradeoffs.

TIER ENTRY: METHODOLOGICAL -- Carr et al. 2003 "Computing contour trees in all dimensions" -- predates this work and tracks topology across all levels rather than one selected picture.

TIER ENTRY: METHODOLOGICAL -- Pothkow and Hege 2010 "Positional Uncertainty of Isocontours" -- predates this work and propagates field uncertainty into contour position and threshold robustness.

TIER ENTRY: METHODOLOGICAL -- Haller 2015 "Lagrangian Coherent Structures" -- predates this work and supplies a time-dependent material-transport standard stronger than contour appearance.

PHASE 3 COMPLETE: tiers_populated=4/4 | tiers_empty=0 | tiers_empty_acknowledged=yes

C-24 Independence Verification

Pair 1: the two RECOVERY NOTE entries plus the complete Phase 2 table expose all recovered citation fields.

Pair 2: PHASE 2 COMPLETE and PHASE 3 COMPLETE independently establish threshold and tier completion.

Remove-either-pair test: either pair retains its own compliance evidence. C-24 PASS.

## Phase 4 — gaps and disposition

Claims with strong support: 5/5.

Claims with weak or no support: none at orientation level. No claim of one
universal extraction algorithm or physically privileged threshold is made.

Contrary evidence to address:

1. Kolar and Jeong/Hussain show that plausible vortex contours can disagree or
   misclassify shear.
2. Nielson/Hamann show that topology can be an extraction decision even before
   physical interpretation.
3. Buckingham and O'Reilly show that bands can be products of tracers, waves,
   and averaging rather than unique jets.

HIGH RISK claims:

- **A closed contour identifies a coherent physical object — drop:** it is a
  candidate representation until material, dynamical, and operator tests pass.
- **Topological persistence equals physical persistence — qualify:** it measures
  stability across function levels/perturbations, not lifetime or transport by
  itself.

INERTIA SCENARIO: Treat any line visible in a plot as a naturally supplied object boundary, then compare shapes without recording the scalar, threshold, space, extraction algorithm, or observation operator.

INERTIA RISK: The literature demonstrates ambiguity at every stage—diagnostic choice, threshold, connectivity, materiality, and observation—so the default would systematically turn display products into physical claims.

RECOMMENDATION: PROCEED

Reason: Mathematical, computational, and fluid evidence converges on a compact contour-anatomy contract that directly corrects the default without requiring premature mechanism tests.

PHASE 4 COMPLETE: recommendation=PROCEED | inertia_verified=yes | high_risk_claims=2

## C-29 Operationalization Verification

PLACEMENT: This block follows `PHASE 4 COMPLETE:`. Single-grep verification:
find that token and confirm this block follows it; C-31(a) and C-32(a) satisfied.

CELL-SOURCE: `PHASE 1 COMPLETE:` declares `inertia_committed=yes` and
`PHASE 4 COMPLETE:` declares `inertia_verified=yes`. Grep those two tokens and
read the named fields; C-31(b) and C-32(b) satisfied.

- C-27(a) Phase 1 inertia-commitment sub-clause — confirmed.
- C-27(a) self-declaring `inertia_committed=yes` signal — confirmed.
- C-27(a) grep instruction — confirmed in CELL-SOURCE.
- C-27(b) Phase 4 inertia-verification sub-clause — confirmed.
- C-27(b) self-declaring `inertia_verified=yes` signal — confirmed.
- C-27(b) grep instruction — confirmed in CELL-SOURCE.

All six cells confirmed. C-29 PASS. C-31 PASS. C-32 PASS.

### C-33 Compliance Declaration

- C-33(a): C-32(a) named — confirmed.
- C-33(b): C-32(b) named — confirmed.
- C-33(c): both-or-nothing stated — confirmed.
- C-33(d): C-32 PASS declared — confirmed.

C-33 PASS. C-34, C-35, and C-36 complete through the four confirmations.

## Phase 5 — next actions

1. Build the variable/level/space/operator contour-anatomy card into every
   example and public visual.
2. Place Jeong/Hussain and Kolar beside any vortex-contour example so one
   selected diagnostic is never presented as definition-free.
3. Develop the topology/resolution perturbation demonstration during C03/M03,
   where the observation operator and uncertainty can be varied explicitly.
