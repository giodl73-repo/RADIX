# X01 — Dimensional Analysis and Similitude

## Identity and responsibility

- **Module:** X01, Dimensional Analysis and Similitude
- **Registry state:** foundation-ready
- **Owner:** Dimensional & Numeracy Editor
- **Consulted roles:** Geophysical Fluid Dynamicist, Dynamical Systems
  Physicist, Observation Operator Steward, Statistical Falsification Auditor
- **Primary dependencies:** C05 comparison grammar and M07 consistency
- **Dependent work:** X02, X06, A01, F1, Chapters 11 and 14

## Question and evidence

**Question:** When do differently named flows occupy a meaningfully comparable
dynamical regime, and which observation can distinguish shared diagnostic
physics from a coincidental numerical overlap?

**Falsifiable claim:** A pair admitted through compatible variables, model
families, dimensionless definitions, uncertainty intervals, and observation
kernels will more often transfer a preregistered within-system consequence than
a pair selected by morphology alone.

The module is currently L2 at most. It supplies explicit formal mappings and
admission gates. It now has a frozen Earth-only development/held-out design,
but the target has not passed admission and its outcomes remain sealed;
therefore it supplies no L3 cross-system result or L4 shared-mechanism result.

Valid results are positive, partial, incompatible, negative, and unresolved.
The conventional baseline is separate domain-native analysis with no
cross-system mapping. The comparison baseline is morphology-only matching
under the same candidate and observation-selection process.

## Unit of analysis

One row is one named feature at one stated scale, depth/pressure kernel, and
time window—not an entire river, lake, ocean, or planet. Changing scale, epoch,
vertical kernel, tracer, retrieval, or averaging rule creates a new row.

## Physical contract

Every row names its dimensional inputs before derived controls:

| Quantity | Symbol | Dimensions | Typical unit | Required qualification |
|---|---|---|---|---|
| velocity scale | `U` | L T^-1 | m s^-1 | mean, RMS, eddy, jet, wave phase, or translation |
| horizontal scale | `L` | L | m | radius, width, wavelength, excursion, or jet spacing |
| active depth | `H` | L | m | channel, layer, equivalent, basin, or scale height |
| Coriolis parameter | `f` | T^-1 | s^-1 | latitude/model definition or directly sourced value |
| PV-gradient parameter | `beta` | L^-1 T^-1 | m^-1 s^-1 | planetary, topographic, or compressional origin |
| gravity/reduced gravity | `g`, `g'` | L T^-2 | m s^-2 | full or explicitly derived buoyancy value |
| buoyancy frequency | `N` | T^-1 | s^-1 | vertical interval and estimator |
| shear magnitude | `S` | T^-1 | s^-1 | component or vector magnitude |
| viscosity/diffusivity | `nu` | L^2 T^-1 | m^2 s^-1 | molecular or effective closure |
| wave speed | `c` | L T^-1 | m s^-1 | external or named vertical/internal mode |
| period and amplitude decay | `P`, `tau_A` | T | s | distinct from cadence and feature lifetime |
| relief and boundary distance | `delta_H`, `d_b` | L | m | signed relief and named material boundary |

Each measured input retains uncertainty or resolution and source identity.
Symmetric interval propagation is a conservative corner envelope, not a
probability distribution; bootstrap, covariance, or Monte Carlo claims require
a separate justified error model.

### Control ledger

| Control | Definition | Question | Stop condition |
|---|---|---|---|
| aspect ratio | `epsilon = H/L` | is a thin-layer approximation plausible? | `H` and `L` refer to different features or hydrostatic closure is unsupported |
| Rossby number | `Ro = U/(|f|L)` | inertia versus rotation | near-equatorial `f`, incompatible velocity/length definitions, or curvature dominates |
| external Froude | `Fr = U/sqrt(gH)` | flow versus external gravity-wave speed | internal mode or equivalent depth is the operative wave |
| reduced-gravity Froude | `Fr_g = U/sqrt(g'H_e)` | flow versus interface/internal speed | `g'` or `H_e` is selected retrospectively |
| deformation radius | `L_d = c/|f|` | rotation versus wave adjustment | wrong vertical mode or equatorial regime |
| equatorial deformation radius | `L_eq = sqrt(c/|beta|)` | equatorial trapping/adjustment | beta definition does not match the model |
| Burger number | `Bu = (L_d/L)^2` | stratification/adjustment versus rotation | uncertainty or mode choice makes overlap non-identifiable |
| gradient Richardson | `Ri = N^2/S^2` | stratification versus vertical shear | bulk and gradient definitions are substituted |
| Reynolds number | `Re = UL/nu` | inertia versus stated viscosity | effective drag is interpreted as molecular viscosity |
| Rhines scale | `L_beta = sqrt(U/|beta|)` | wave/turbulence anisotropization scale | constants or `U` are tuned to observed jet spacing |
| Rhines ratio | `R_beta = L/L_beta` | feature spacing relative to that scale | spacing and scale are not measured independently |
| Mach number | `Ma = U/c_sound` | velocity-fluctuation compressibility | low Mach is used to erase background density stratification |
| amplitude memory | `M_A = pi tau_A/P` | amplitude decay relative to period | lifetime replaces amplitude e-folding or no mode is identified |
| signed relief | `T = delta_H/H` | strength/direction of depth change | surface flow is not coupled to the bottom |
| boundary proximity | `B_d = d_b/L` | named boundary near feature scale | proximity is interpreted as demonstrated influence |

## Approximation ledger

Each case selects a primary model family and records excluded physics:

- one-dimensional Saint-Venant;
- two-dimensional shallow water;
- layered reduced gravity;
- Boussinesq primitive equations;
- quasigeostrophic;
- anelastic rotating convection;
- fully compressible flow.

Shared conservation laws do not permit silent interchange among these
approximations. A bridge maps variables, coefficients, boundaries, and
observations; it does not replace either domain's governing equations.

## Selection and transition

| Function | Candidate process | Required diagnostic |
|---|---|---|
| sets available states | geometry, stratification, rotation, boundary conditions | model eligibility and mode/scale ledger |
| chooses among states | instability, forcing, wave–mean-flow interaction, hydraulic transition | onset, balance, flux, or transition response |
| maintains persistence | energy/momentum input, damping, PV barriers, material retention | budget, permeability, residence/exchange time |
| changes visibility | tracer physics, retrieval kernel, averaging, filtering | operator sensitivity using the same physical state |

The same jet-like image can arise from beta-organized turbulence,
boundary-imposed flow, differential forcing, a tracer band without a velocity
jet, or averaging/filtering. Regime overlap must therefore be followed by a
mechanism-specific diagnostic.

## Observation contract

For each case, C03 specifies `y = H(x) + noise`, including horizontal and
vertical/pressure kernel, cadence, averaging, missingness, filtering, and
retrieval assumptions. M03 then performs inference through that operator.

Direct velocity, model velocity, cloud-tracked pattern motion, sea-surface
height-derived balanced flow, tracer concentration, radiance, and gravity
inversion are distinct products. A pair stops as incompatible when no declared
operator maps them to a common physical quantity at adequate resolution.

## Nulls and held-out tests

The flexible null reproduces candidate selection, scale choice, velocity
definition, model-family choice, transform choice, and observation filtering.
Mechanism-specific alternatives include channel curvature, imposed geometry,
wrong equivalent depth, tidal/sampling aliases, boundary forcing, tracer-only
bands, translation, and post-hoc beta or velocity selection.

A prospective comparison must freeze:

1. source identifiers, masks, kernels, and time windows;
2. dimensional values and uncertainty before cross-system scoring;
3. model family and dimensionless definitions;
4. within-system diagnostic and null;
5. pair eligibility, score, acceptance threshold, and stopping rule.

Stop at L2 when controls overlap but no consequence transfers. A no-match or
operator incompatibility is a completed result.

## Literature and lineage

The independently inspected 18-source lineage and its remaining expansion
queue are summarized in [`LITERATURE-MAP.md`](LITERATURE-MAP.md). The review
supports a shared regime-comparison program, not a shared ocean–gas-giant
mechanism. Literature inspection is complete; an Earth-only calibration and
held-out consequence are still required before `research-ready` status.

## Custody and validation

- migration receipt: [`MIGRATION-RECEIPT.md`](MIGRATION-RECEIPT.md);
- source/destination ledger:
  [`../../provenance/fluid-method-migration-receipt.csv`](../../provenance/fluid-method-migration-receipt.csv);
- upstream tests: 28 passing;
- CONTOUR parity extension: 1 passing;
- public claim ceiling: L2 until a held-out pair passes.

## Exit decision

The generic method foundation and standard-depth literature review are ready.
The module remains below `research-ready` until at least one Earth-only
calibration case has complete source, dimensional, observation, model, null,
score, uncertainty, and held-out-consequence receipts.

The first calibration design and its pre-download contradiction are preserved
in [`CALIBRATION-CONTRACT.md`](CALIBRATION-CONTRACT.md). Its velocity outcomes
remained sealed. The replacement design is frozen in
[`CALIBRATION-CONTRACT-v1.md`](CALIBRATION-CONTRACT-v1.md): Tahoe is a disclosed
development anchor and Sicily C01 is the sole held-out target. C01 admission,
implementation freeze, and outcome analysis remain pending. Its Stage A
custody/operator audit retained 11 deployments; ERA5 event/control admission is
the next sealed gate.
