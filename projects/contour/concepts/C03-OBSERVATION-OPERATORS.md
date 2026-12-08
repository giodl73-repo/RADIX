# C03 — Observation Operators

**Registry state:** `survey-ready`

**Traversal state:** orientation, controlled analytic sensitivity test, and standard role review complete

**Evidence ceiling:** L2 formal and methodological framework. A declared
forward operator and sensitivity test can bound what a product represents; they
do not prove that a retrieved feature is physically real or mechanistically
shared.

## Plain-language question

How does a physical state become a voltage, photon count, profile, pixel,
retrieved field, gridded product, contour, spectrum, or catalog row—and which
parts of the visible structure entered during that conversion?

## Scope

C03 specifies forward observation chains and tests their sensitivity. It owns
the mapping from state to possible data, including sensor support, resolution,
sampling, calibration, retrieval, priors, quality control, gridding, and
display. M03 later performs inference through these operators; it does not own
their physical specification.

![Observation chain from physical state to displayed product](figures/figure-c03-observation-chain.svg)

## Conventional mathematical baseline

For physical/model state `x`, operator configuration `phi`, and recorded data
`y`, write schematically

\[
y = H_{\phi}(x) + \epsilon.
\]

The residual error `epsilon` contains only contributions not already represented
inside `H_phi`; the same error source must not be counted twice. Error need not
be additive, independent, Gaussian, or state-independent; this notation is a
ledger, not an assumption. A useful expanded chain is

\[
x \xrightarrow{R} r
  \xrightarrow{S} s
  \xrightarrow{C} d
  \xrightarrow{G} \hat q
  \xrightarrow{B} g
  \xrightarrow{P} v,
\]

where:

- `R` maps state to a physical signal such as radiance, travel time, pressure,
  acceleration, or emitted spectrum;
- `S` applies instrument spatial, spectral, temporal, and angular response;
- `C` covers sampling, digitization, calibration, and low-level corrections;
- `G` retrieves a geophysical or physical quantity, usually with assumptions
  and prior information;
- `B` bins, interpolates, merges, composites, or assimilates records;
- `P` selects coordinates, thresholds, colors, contours, and display.

The symbols are generic; product-level names and boundaries differ among
instrument communities and must be declared per dataset.

For a differentiable operator, the Jacobian

\[
K = \frac{\partial H}{\partial x}
\]

describes local measurement sensitivity. For a retrieval `xhat`, the averaging
kernel

\[
A = \frac{\partial \hat x}{\partial x}
\]

describes how perturbations in the true state appear in the retrieved state.
Neither matrix is automatically identity; weak or broad rows expose missing or
smoothed information.

## Eight main themes

| Theme | Domain-native account | Why it matters |
|---|---|---|
| Measurand before instrument | Name the physical quantity intended to be measured and the state variables required to predict it. | Brightness temperature, kinetic temperature, radiance, velocity, tracer concentration, and pressure are not synonyms. |
| Forward chain, not finished product | Trace state → physical signal → sensor → calibration → retrieval → gridding → display. | A Level-3 map is several operators removed from a local physical state. |
| Support and response kernel | Every record integrates over spatial footprint, depth/pressure weighting, exposure time, spectral band, viewing geometry, and point-spread function. | A pixel is not a point and different instruments see different weighted volumes. |
| Sampling and aliasing | Cadence, track spacing, swath gaps, cloud masks, and irregular coverage determine which scales are observable or aliased. | A wave, jet, or eddy can shift, disappear, or masquerade as another scale. |
| Retrieval and prior dependence | Inverse problems are often ill-posed; regularization, priors, constraints, and forward-model approximations select among compatible states. | A retrieved profile or depth is not raw measurement and can inherit prior structure. |
| Error and representation uncertainty | Instrument, calibration, forward-model, sampling, representativeness, and preprocessing errors have different correlations and meanings. | One scalar “error bar” rarely describes feature position, width, topology, and coverage. |
| Selection, quality control, and missingness | Detection limits, flags, cloud screening, catalog completeness, censoring, and rejection rules determine which records exist. | Absence of a plotted feature can mean unobserved or filtered, not physically absent. |
| Harmonization and sensitivity | Comparisons require compatible kernels or explicit forward modeling; operator components must be perturbed separately. | Sharpening both images or placing them on one grid does not make their information content equal. |

## Observation-operator contract

Every admitted dataset or comparison must record:

| Field | Required declaration |
|---|---|
| Target state `x` | Physical variables, domain, time, coordinates, and governing model used by `H`. |
| Measurand/signal `r` | Radiance, displacement, travel time, acceleration, count, voltage, spectrum, or direct contact measurement. |
| Instrument response `S` | Spatial PSF/footprint, spectral response, temporal integration, angular/view geometry, vertical weighting. |
| Sampling | Cadence, tracks/swaths/stations, gaps, masks, irregularity, and anti-alias filtering. |
| Calibration `C` | Raw-to-calibrated transformations, reference standards, drift correction, and version. |
| Retrieval `G` | Forward model, inversion algorithm, state vector, priors, regularization, constraints, convergence. |
| Averaging kernel/Jacobian | Sensitivity, degrees of freedom, null space, and resolution where available. |
| Processing `B` | Binning, interpolation, objective mapping, compositing, merging, assimilation, and smoothing. |
| Selection/QC | Detection threshold, flags, exclusions, completeness, and missingness mechanism. |
| Error model | Instrument, calibration, operator, representativeness, preprocessing, and model-discrepancy components plus covariance. |
| Product semantics | Direct measurement, calibrated signal, retrieval, analysis, model-assisted field, or display derivative. |
| Display `P` | Projection, normalization, color scale, contour level, clipping, and downsampling. |
| Provenance | Mission/instrument, product ID, version, processing date, code, source URL, and license. |
| Valid support | Region, season, geometry, signal range, quality class, and failure conditions. |
| Sensitivity plan | Which operator components will be varied and which feature metrics will be scored. |

## Product-level vocabulary

| Term | Operational use | Main caution |
|---|---|---|
| raw/telemetry | instrument counts and ancillary engineering records | may already include onboard integration, compression, and selection |
| calibrated signal | physical signal units after calibration/geolocation | not necessarily the target geophysical state |
| retrieval | inferred state variable from signals and a forward model | prior, regularization, and null-space dependence matter |
| gridded/composite product | samples mapped or combined onto regular support/time | interpolation and missingness can create smooth apparent continuity |
| analysis/reanalysis | model and observations combined through assimilation | dynamically complete but model- and covariance-dependent |
| derived/display product | gradients, eddies, classes, contours, RGB images, embeddings | feature algorithm and display choices are additional operators |

These labels are a generic translation aid, not a claim that every mission uses
the same numbered level convention.

## Opening worked example — rotating fluids

| Product | What is directly sensed | Main operator chain | Visible structure at risk |
|---|---|---|---|
| river gauge stage | pressure, travel time, or contact level near one site | calibration → datum conversion → rating/level record | discharge and reach-wide inundation require additional models |
| lake thermistor profile | sensor temperature over finite response time/depth uncertainty | calibration → time/depth sampling → QC/interpolation | thermocline width and timing depend on spacing and response |
| Argo temperature/salinity | in-situ conductivity, temperature, pressure along a drifting ascent | calibration → response corrections → QC → pressure-level interpolation | fronts and water-mass boundaries are sparsely sampled snapshots |
| satellite SST | band-integrated top-of-atmosphere radiance | radiative transfer → sensor PSF → calibration → cloud screening → retrieval → compositing | skin/subskin/bulk temperature, cloud gaps, fronts, and diurnal signals differ |
| altimetric sea-surface height | radar range plus orbit/geophysical corrections | waveform/range → corrections → along-track sampling → mapping/merging | mapped eddies and currents inherit track spacing and objective mapping |
| geostrophic current | no direct velocity measurement | SSH retrieval/map → gradient → balance assumption | ageostrophic, vertical, coastal, and high-frequency motion is omitted |
| Jupiter cloud-tracked wind | reflected-light cloud texture displacement | radiance image → navigation → feature tracking → vertical assignment | tracer motion, wind, pressure level, and deep flow are not identical |
| Jupiter gravity-derived jet depth | spacecraft Doppler/gravity harmonics | orbit dynamics → gravity inversion → interior subtraction → thermal-wind/dynamical model | inferred depth depends on model family and regularization |
| Saturn thermal/cloud image | band-specific radiance | viewing geometry → calibration → retrieval/compositing → map projection | brightness, temperature, aerosol, chemistry, and wind boundaries can differ |

## Cross-system examples

| Domain | State of interest | Observation | Key non-identity |
|---|---|---|---|
| orbital architecture | bodies and orbital elements | detections, astrometry, fitted orbit catalog | catalog rows are selected and fitted, not direct phase-space states |
| atomic spectra | quantum state/populations and transition dynamics | photon counts versus wavelength/frequency | a line profile includes instrument response, broadening, selection rules, and environment |
| microscopy | material/biological field | photons convolved with optical PSF and detector response | image objects and widths depend on blur, deconvolution, threshold, and labeling |
| seismology | subsurface structure | surface waveforms/travel times | inversion resolution and null spaces vary with source-receiver geometry |
| astronomy | sky intensity/spectrum | telescope PSF, bandpass, cadence, detection pipeline | source morphology and catalog completeness are instrument-dependent |

## Controlled analytic sensitivity test

This orientation includes a minimal test of the registry gate without touching
parked empirical outcomes.

Let a one-dimensional physical feature be a Gaussian, where `a` has the units
of `x` and `z`, `z0`, `sigma_x`, and `sigma_h` have units of length,

\[
x(z)=a\exp\left[-\frac{(z-z_0)^2}{2\sigma_x^2}\right]
\]

and let the normalized instrument point-spread function be Gaussian with width
`sigma_h`. Convolution gives an observed feature with

\[
\sigma_y=\sqrt{\sigma_x^2+\sigma_h^2}, \qquad
a_y=a\frac{\sigma_x}{\sqrt{\sigma_x^2+\sigma_h^2}}.
\]

The center remains `z0` only for a symmetric, shift-invariant kernel with
complete support. As `sigma_h` increases, the feature broadens and its peak
falls even though the physical state is unchanged. Sampling at interval
`Delta z` adds phase-dependent localization error and cannot reliably recover
variation above its supported bandwidth without additional assumptions.

### Test ledger

| Element | Frozen value/range | Scored consequence |
|---|---|---|
| truth | `a`, `z0`, `sigma_x` fixed | physical amplitude, center, width |
| operator perturbation | `sigma_h/sigma_x` from 0 to 2 | apparent width and peak |
| sampling perturbation | `Delta z/sigma_x` from 0.1 to 2 plus grid phase | peak, center, detectability |
| display perturbation | fixed versus adaptive color limits and threshold | apparent presence and boundary |
| invariant check | integrated area under linear normalized convolution with complete support | distinguishes conserved signal from changing peak/width |
| failure condition | kernel asymmetric, spatially varying, truncated, or nonlinear | analytic formulas no longer suffice; numerical forward model required |

This test establishes the narrow L2 result that observed width and amplitude
are joint properties of state and operator. It does not show that any real
instrument has a Gaussian PSF.

## Comparison and harmonization rules

1. Compare measured signals directly only when measurands and support match.
2. Prefer forward-modeling each candidate state through its native operator.
3. When matching resolution, degrade the sharper product toward a declared
   common kernel; do not claim that deconvolution creates missing information.
4. Propagate masks, coverage, averaging kernels, and correlated uncertainty.
5. Score both feature stability and information loss after harmonization.
6. Keep native-resolution results beside harmonized results.

## Counterexamples that set the boundary

1. A smooth global altimetry map is not a direct snapshot measured at every
   pixel; it is constructed from tracks, corrections, and mapping.
2. Two SST products on the same grid can represent different depth, time,
   cloud, bandpass, and compositing kernels.
3. Sharpening an image can improve apparent edges while amplifying noise and
   prior/regularization assumptions.
4. A non-detection in a catalog does not establish physical absence below an
   unmodeled completeness threshold.
5. A gravity inversion can constrain deep flow without directly imaging or
   measuring local wind at depth.
6. An averaging-kernel correction can still retain prior-induced bias when the
   comparison prior differs from the unknown population mean.

## Research queue

### Explanatory questions

1. Turn the analytic blur test into an interactive width/sampling/display
   demonstration.
2. Trace one satellite product from radiance through retrieval to a published
   contour with actual versioned metadata.
3. Explain direct measurement, retrieval, analysis, and display derivative
   through one ocean example.

### Cross-system comparison questions

1. What common latent quantity can ocean and gas-giant instruments both
   constrain without pretending their kernels are identical?
2. Can atomic line, orbital catalog, and fluid-image comparisons share one
   operator contract while retaining domain-specific signal physics?
3. Which structures survive deliberate degradation to compatible support?

### Candidate later validations

- Forward-model one truth field through altimeter-like, imager-like, and sparse
  in-situ operators; compare contour topology and feature recovery.
- Perturb cloud mask, track spacing, PSF, retrieval prior, mapping scale, and
  display threshold separately and jointly; freeze the perturbation grid and
  score before inspecting the target product.
- Reproduce one published averaging-kernel intercomparison and quantify
  prior-induced bias.
- Construct operator-aware nulls in M01 and inference in M03 only after the C03
  contract is frozen for a selected case.

### Deliberately deferred

- one universal error covariance or product-level taxonomy;
- deconvolution as recovery of unmeasured truth;
- empirical comparison using the sealed Sicily outcomes;
- operator-aware inference, which belongs to M03;
- mechanism claims from operator-harmonized morphology alone.

## Literature basis

The standard-depth source map is
[`../signals/discover/literature/c03-observation-operators-literature-2026-08-14.md`](../signals/discover/literature/c03-observation-operators-literature-2026-08-14.md).

## Orientation decision

Promote C03 from `planned` to `survey-ready`. The orientation names a composite
forward operator and executes a controlled analytic sensitivity test, satisfying
the registry gate at L2 without opening any empirical target. The standard
review is recorded in
[`../signals/roles/check/c03-observation-operators-roles-check-2026-08-14.md`](../signals/roles/check/c03-observation-operators-roles-check-2026-08-14.md).
All P2 findings are resolved. Dataset-specific operator custody, empirical
sensitivity, and inference remain later gates.
