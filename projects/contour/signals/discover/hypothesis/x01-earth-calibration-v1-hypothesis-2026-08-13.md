---
skill: discover-hypothesis
topic: x01-earth-calibration-v1
date: 2026-08-13
confidence: 45
verdict: OPEN
---

# X01 Earth calibration v1 hypothesis

## Phase 1 — hypothesis

**Claim:** A diagnostic and thresholds fixed using the disclosed Lake Tahoe
development anchor will transfer prospectively to the Sicily Channel C01 fixed
mooring, selected without a disclosed inertial outcome: in independently
wind-selected relaxation windows, admitted C01 horizontal velocity will have a
dominant response within 15% of local Coriolis frequency and clockwise rotary
polarization in at least 70% of eligible windows.

**Falsification condition:** The claim is false if an admitted C01 target has
median `r_f = |omega_peak|/|f|` outside `[0.85, 1.15]`, clockwise polarization
in fewer than 70% of eligible windows, or no positive event-minus-control
advantage. A failed physical/operator gate is `INCOMPATIBLE`; inaccessible or
insufficient metadata are `UNRESOLVED`, not a favorable result.

**Confidence:** 45/100. Rotation gives a strong frequency prior, while a
coarse wind proxy, trench geometry, tides, vertical propagation, damping, and
the still-unknown C01 observation kernel make transfer uncertain.

**Hypothesis class:**

- [ ] Behavioral
- [x] Technical
- [ ] Market
- [x] Causal, conditional on the frozen wind-event, operator, and alternative-cause tests

## Phase 2 — prior and independence

Tahoe is a disclosed development anchor: its archive and publication already
name rotational response. It may test code behavior and lock conventions, but
it is not counted as held out and cannot supply evidence for blind selection.
C01 alone is prospective. Its public record named generic hydrodynamics and
current velocity but did not disclose the sealed peak or rotary consequence.

The v0 thresholds are inherited unchanged where applicable. The target,
forcing selector, minimum event count, depth rule, controls, and stopping rule
below are frozen before C01 velocity access.

### Values that would change the belief

| Evidence | Frozen threshold |
|---|---|
| Operator admission | cadence `<= P_f/8`; every analysis gap `<= P_f/4`; at least `8 P_f` support; known east/north axes; a QC-admitted bin within `100 +/- 25 m`; at least eight eligible events |
| Frequency consequence | median `r_f` outside `[0.85, 1.15]` falsifies |
| Rotary consequence | clockwise fraction below 70% falsifies |
| Specificity | 95% interval for event-minus-control joint-pass difference including zero falsifies the causal portion |

At C01's published median latitude `phi = 37.379556 deg N`, using
`f = 2 Omega sin(phi)` and `Omega = 7.2921159e-5 s^-1` gives
`f = 8.854e-5 s^-1` and `P_f = 2 pi/|f| = 19.71 h`. The corresponding
admission limits are about 2.46 h cadence and 4.93 h maximum gap. These are
derived gates, not observed C01 values.

## Phase 3 — frozen tests

### Test 1 — custody and observation admission

- **Allowed access:** PANGAEA catalogue/file identity; retrieval date and
  hashes; NetCDF global and variable headers; coordinate and time variables;
  non-velocity instrument attributes; and generic instrument quality flags,
  masks, and their values when their definitions do not encode the target
  frequency, polarization, or velocity-magnitude outcome.
- **Forbidden access:** horizontal velocity values, velocity-derived plots,
  spectra, filtered velocity products, peak estimates, polarization, and any
  prose or paper reporting those outcomes.
- **Pass:** all custody fields are traceable; east/north velocity is direct or
  reversibly transformed; cadence, gaps, eight-period support, and the fixed
  100 m depth kernel meet the table above; the conflicting public instrument
  frequency and end-date fields are resolved from file custody; quality
  filtering is defined without outcome tuning.
- **Stop:** mark `INCOMPATIBLE` on a physical/operator failure and
  `UNRESOLVED` when the gate cannot be evaluated without opening a forbidden
  field. Do not choose another bin, depth, mooring, or threshold after failure.

### Test 2 — independent forcing manifest

For each C01 deployment, retrieve ERA5 hourly 10 m eastward and northward wind
at the nearest grid point and record the grid coordinate, product DOI, query,
retrieval receipt, and hashes. Let `W` be the six-hour centered mean wind
speed.

1. A forcing event is a local maximum with `W` at or above that deployment's
   95th percentile.
2. Its relaxation origin `t0` is the first subsequent time within 24 h at
   which `W` remains below the deployment's 60th percentile for six hours.
3. The outcome window is `[t0, t0 + 8 P_f]`. Eight periods give nominal
   Fourier-bin spacing `0.125 |f|`, fine enough to evaluate the frozen +/-15%
   band without zero-padding being mistaken for resolution.
4. Windows must be separated by at least `9 P_f`; retain the stronger forcing
   maximum when candidates conflict.
5. Require at least eight QC-eligible windows after rules 1–4 and the frozen
   gap rule; otherwise stop as `INCOMPATIBLE` for this experiment.

This manifest is constructed and hashed without reading C01 velocity. ERA5 is
treated as a roughly 31 km, hourly reanalysis operator, not local wind truth.

### Test 3 — sealed velocity consequence

At the fixed depth bin closest to 100 m within `100 +/- 25 m`, transform the
declared east/north components to complex velocity `z = u + i v`. For every
window, remove its mean and linear trend, apply one Hann taper, and estimate the
two-sided rotary spectrum on the native regular time grid. If the time grid is
not regular after the frozen gap rule, the target is incompatible with this v1
estimator; do not substitute an estimator after outcome release.

Within the predeclared search band `0.5 <= |omega|/|f| <= 2.0`, record the
largest velocity-power peak and its physical rotation direction. An event
passes jointly only if its peak lies in `[0.85, 1.15]` and the rotary component
is clockwise when viewed from above, the Northern Hemisphere inertial sense.
Convert estimator frequencies to angular units before computing `r_f`; record
the native estimator resolution and do not count zero-padding as added
resolution.
The target passes if median `r_f` is in band and at least 70% of eligible
events pass the rotary rule.

### Test 4 — specificity controls

- **Time-shift control:** replay each eligible window at `t0 + 10 P_f`; reject
  overlaps with any declared event and move to `t0 - 10 P_f` if clean. If
  neither is clean, discard that matched pair before unsealing.
- **Season-matched control:** within the same calendar month and deployment,
  choose a non-event origin at least `2 P_f` from every event, with no
  95th-percentile forcing maximum in its preceding 24 h. Minimize
  `|W_control - W(t0)|` and break ties by earliest UTC time.
- **Score:** joint frequency-plus-rotation pass fraction. Resample matched
  event/control pairs 10,000 times with replacement using a fixed seed recorded
  in the analysis manifest; report the 2.5th and 97.5th percentiles. Require at
  least eight complete matched pairs per control. The causal portion survives
  only if the 95% interval for each event-minus-control difference is strictly
  above zero.

## Confirmation-bias and alternative-cause audit

Tides, background Sicily Channel flow, topographic steering, remote forcing,
vertical wave propagation, and interpolation/filtering could create or mask a
peak. They are competing explanations, not post-result rescue clauses. The
fixed frequency search band includes—but does not relabel—these alternatives;
the forcing controls test specificity, and a later causal audit must determine
whether tidal constituents or operator transfer functions demand a
pre-outcome negative control.

## Investigation sequence

1. Freeze this hypothesis and `X01-EARTH-CAL-v1` contract.
2. Retrieve only C01 custody, headers, coordinates, time, attributes, and QC;
   issue the operator-admission verdict.
3. If admitted, freeze and hash ERA5 retrieval and event/control manifests.
4. Implement and Tahoe-test the diagnostic without C01 velocity access; freeze
   code commit, environment, estimator, and seed. Tahoe is a conformance test,
   not a tuning loop: any diagnostic change after seeing its test output closes
   v1 and requires a separately versioned replacement.
5. Run `/discover-causal` and `/discover-coherence`; resolve every blocking
   contradiction before unsealing.
6. Open C01 velocity once, run the sealed analysis once, preserve every exit
   state, and synthesize `PROCEED`, `PAUSE`, or `PIVOT`.

## Amend — three sharpenings

1. **Restored independence:** Tahoe is development-only; only C01 is held out.
2. **Froze the operator:** target depth, cadence, gap, eight-period support,
   event count, regular-grid estimator, and forbidden fields now have stopping
   rules.
3. **Made forcing testable:** ERA5 windows are selected without velocity and
   must beat two matched controls rather than merely recover a familiar peak.

## Decision

`OPEN`. Candidate discovery supports a prospective target freeze, not target
admission or a positive result. C01 velocity outcomes remain sealed.

### Stage A result — 2026-08-13

Custody/header/time/depth/QC replay retained 11 operator-candidate deployments
without reading velocity values. Two files lack the frozen depth, two lack
eight-period QC support, and one has a horizontal-axis metadata conflict. Full
admission remains open pending at least eight complete ERA5-selected matched
pairs. See
[`../websearch/x01-c01-admission-websearch-2026-08-13.md`](../websearch/x01-c01-admission-websearch-2026-08-13.md)
and
[`../../../methods/dimensional-regime-comparison/C01-ADMISSION-RECEIPT.md`](../../../methods/dimensional-regime-comparison/C01-ADMISSION-RECEIPT.md).
