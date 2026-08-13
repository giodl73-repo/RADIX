# RESONANCE Asset Map

## Purpose

The research architecture in [`PROGRAM.md`](PROGRAM.md) was defined before this
inventory. This map now asks which existing RESONANCE assets can fill it without
letting inherited directory names or claims determine CONTOUR’s ontology.

## Admission classes

- **A — migrate:** central, independently readable, and already evidence-gated.
- **B — adapt:** useful material, but rewrite from standard domain variables and
  re-audit claims before admission.
- **C — reference:** use as question inventory or provenance; do not copy.
- **D — exclude:** outside CONTOUR or dependent on an incompatible ontology.

No class raises evidence status. File-level migration still requires source
repository and commit, path, authorship, license disposition,
source/derived/generated class, hash, and replay or inspection review. An
unknown or incompatible license blocks publication and copying; it does not
block recording the source as a reference.

Each admitted or referenced file receives a row based on
[`provenance/asset-manifest-template.csv`](provenance/asset-manifest-template.csv).
The planning table below never substitutes for that file-level manifest.

## High-value assets

| RESONANCE source | Class | CONTOUR destination | Program coverage | Required work |
|---|---|---|---|---|
| `research/it3-macroscopic-atom-audit/` | A | `concepts/` and `cases/atomic-orbital-architecture/` | C02, C04, A02, A03, M01–M04 | concept core migrated; evidence/audit waits for exact case custody |
| `research/planetary-fluid-atlas/` | A | `cases/ocean-gas-giants/` | C01–C03, S02–S07, A01, M03, F1/F5 | build 227-file dependency/hash/license graph; preserve frozen state |
| `research/fluid-regime-comparison/` | A | `methods/dimensional-regime-comparison/` | X01, X02, X06, A01, M02–M04 | migrate calculator/tests/protocol only after dependency audit |
| IT³ hypothesis/web/literature signals | A | `cases/atomic-orbital-architecture/evidence/` | A02/A03, M01–M04, M06 | migrate with dates, citations, and external-claim ceiling |
| `research/field-information-geometry/MODULE.md` | B | `methods/representation-ladder/` | C01–C05, S05, M03/M04 | extract diagram→math→physics→semantics and inverse-problem discipline; exclude case workbench wholesale |
| `research/synchronization/` | B | `cases/coupled-oscillators/` | S02, A04 | restart from Kuramoto/oscillator literature; audit asserted exact RMM identity |
| `research/scale/` | B | `methods/scale-transfer/` | X01–X06 | retain “one variable or analogy family?” test; exclude unproved fixed-point conclusions |
| `research/atomic-physics/` | C/B | `cases/atomic-orbital-architecture/source-pool/` | S01, S04, A03 | question inventory only until rewritten from standard Hamiltonians and spectroscopy |
| `research/molecular-physics/` | C/B | future molecular modes case | S01, S04, S08, A03 | separate binding/folding physics from universal R claims |
| `research/asymmetric-equilibria/` | C/B | future symmetry-breaking case | S04, S08, A05 | retain fixed-point/symmetry questions; discard 90/10 universality prior |
| `research/quantum-condensed-matter/` | C | future source pool | S01, S05, A06 | inventory specific standard-physics artifacts before admission |
| `research/nuclear-physics/` | C | transition/hazard source pool | S07, M05 | use conventional decay/barrier material; audit framework mappings |
| `research/mathematical-resonance/` | C | analogy-failure/source history | C04, S02, X06, Y04 | no wholesale migration; many claims use “resonance” philosophically |
| `research/dynamics/` | C | methods question pool | S04, S07–S09 | extract standard dynamic questions only; RMM ODE/Lindblad identity claims require separate audit |
| `research/observer/` and `research/measure/` | C | observation methods candidate | C03, M03 | inspect for standard reusable measurement content before classification |
| `research/materials/` and `research/chemistry/` | C | pattern-forming matter source pool | S03/S04/S09, A05 | admit only bounded domain-native cases |
| `research/sacred-geometry-circuits/` | C/D | none initially | possible A04/A06 only | geometry/circuit cases need independent source and measurement gates; not foundation material |
| social, historical, archaeological, launch, book, and RMM-canon trees | D | remain in RESONANCE | none | outside scientific scope or dependent on RESONANCE ontology |

## Coverage by program part

### Part I — Seeing structure

**Strong existing coverage:**

- state-space and claim ladders in the migrated concept core;
- observation and visibility contracts in Planetary Fluid Atlas;
- diagram/mathematics/physics/semantics separation in Field–Information
  Geometry.

**Gaps:**

- a general level-set/contour primer;
- parameter-space and bifurcation-diagram treatment;
- a unified observation-operator notation and taxonomy.

### Part II — Structure selectors

| Selector | Existing depth | Best source | Gap |
|---|---|---|---|
| spectra/eigenmodes | medium but framework-heavy | atomic physics, fluid basin modes | standard derivation and controlled crosswalk |
| resonance/phase locking | high but scattered | synchronization, orbital, fluid resonance contracts | one strict selector module and counterexamples |
| boundaries/geometry | high for oceans | Planetary Fluid Atlas, fluid regimes | atomic/material boundary comparison |
| instability/bifurcation | low/medium | asymmetric equilibria, dynamics, materials | domain-native foundation module |
| topology/invariants | high but separate | field-information geometry | compact standard-physics synthesis |
| turbulent organization | high | fluid modules | mature migration candidate |
| metastability/escape | medium | IT³ comparisons, nuclear/dynamics pools | hazard intervention and mechanism comparison |
| symmetry breaking | medium but overclaimed | asymmetric equilibria, atomic/material pools | remove universal-ratio prior; build controlled cases |
| self-organization/feedback | low/scattered | fluids, materials, ecology candidates | explicit forcing/dissipation budget module |

### Part III — Scale and transfer

**Assets:** fluid nondimensional regime calculator; SCALE question architecture;
IT³ discrete-scale hypothesis; ocean–planet held-out transfer contracts.

**Gaps:** a neutral dimensional-analysis primer, coarse-graining literature,
universality-class standards, and a formal negative-transfer matrix.

### Part IV — Case atlas

- A01 fluids: asset-rich and closest to migration.
- A02 orbital: concept-rich; needs conventional orbital-dynamics spine.
- A03 atomic: question-rich; needs clean standard-physics rebuild.
- A04 oscillators: large upstream module but requires identity-claim audit.
- A05 pattern-forming matter: mostly new work.
- A06 topology/fields: many upstream assets, but only a narrow audited subset
  belongs initially.

### Part V — Inference and proof

**Strong reusable practices:** preregistration, evidence ceilings, source
receipts, held-out nulls, dimensional and consistency validation, coherence
audits, and immutable continuity.

**Migration rule:** extract these as generic methods rather than copying agent,
launch, or program-specific machinery.

### Part VI — Synthesis

Almost entirely new. RESONANCE supplies examples, not the final taxonomy. The
selector atlas, negative-transfer atlas, universality ledger, and open
predictions should be authored only after flagship custody and method parity.

## Current readiness estimate

These ordinal judgments describe inventory readiness, not scientific support or
percent completion. They are updated only from file-level manifests.

| Program part | Inventory readiness | Basis | Principal deficit |
|---|---|---|---|
| I — Seeing structure | substantial | migrated concept core plus observation contracts | neutral contour primer and unified notation |
| II — Structure selectors | partial | deep but scattered resonance/fluid assets | domain-native derivations, counterexamples, interaction records |
| III — Scale and transfer | partial | fluid calculator and candidate hypotheses | neutral scale-transfer and negative-transfer methods |
| IV — Case atlas | uneven | A01 is asset-rich; other cases are question-rich | conventional baselines and compatible observations |
| V — Inference and proof | substantial in practice, partial in neutral documentation | reusable validation and custody habits | framework-independent methods and end-to-end replay |
| VI — Synthesis | sparse | examples only | results must be authored after cross-case tests |

## Migration order implied by the map

1. Freeze program, story TOC, and standard module contract.
2. Complete Planetary Fluid Atlas file-level manifest.
3. Migrate fluid regime method and tests.
4. Migrate IT³ evidence as an explicitly bounded audit.
5. Author neutral C01–C05 methods from migrated concepts and observation work.
6. Build selector modules S01–S09 one at a time from standard literature,
   admitting Class B excerpts only after role review.
7. Expand beyond the two flagship cases only when a selector needs a controlled
   discriminating example.
8. Write synthesis last.

## Key conclusion

RESONANCE contains substantial raw material, especially for fluids, provenance,
comparison discipline, and candidate cross-scale questions. It does not already
contain CONTOUR in finished form. The new repository’s main intellectual work is
the neutral selector taxonomy, scale-transfer method, negative-transfer record,
and integrated story connecting them.
