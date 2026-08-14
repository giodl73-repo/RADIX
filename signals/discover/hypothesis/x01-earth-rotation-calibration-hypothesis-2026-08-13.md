---
skill: discover-hypothesis
topic: x01-earth-rotation-calibration
date: 2026-08-13
confidence: 55
verdict: CONTRADICTED
---

# X01 Earth rotation calibration hypothesis

## Phase 1 — the hypothesis

**Claim:** Selected only from forcing and instrument metadata, the Lake Tahoe
wind-relaxation case (`LAK-TAHOE-UPWELL-2018`) and the tropical-cyclone ocean
wake case (`OCE-TC-NI-WAKE`) will pass a frozen rotation-turning admission gate
and, in sealed velocity outcomes, both will exhibit a dominant response within
15% of the local inertial frequency and the hemisphere-correct rotary
polarization.

**Falsification condition:** The claim is false if either physically eligible
case lacks a held-out velocity peak in `0.85 <= |omega_peak|/|f| <= 1.15`, or if
fewer than 70% of its eligible held-out windows have the hemisphere-correct
rotary sign; archive failure without a physical result is `UNRESOLVED`, not a
falsification.

**Confidence:** 55/100. The Coriolis prediction is strong, but the present
metadata do not yet establish comparable cadence, windows, depth support,
forcing isolation, gaps, or uncertainty.

**Hypothesis class:**

- [ ] Behavioral
- [x] Technical
- [ ] Market
- [x] Causal — conditional claim that an impulsive wind disturbance in an
  admitted rotating, stratified fluid produces the sealed near-inertial
  velocity consequence.

## Phase 2 — the prior

**Team belief before:** A lake disturbed by a strong wind event and an ocean
disturbed by a tropical cyclone should show comparable rotation-controlled
relaxation once time is normalized by local Coriolis frequency.

**Origin of the prior:** Physical theory plus the inherited `rotation_turning`
classification in the source case intake; not an inspection of the candidate
velocity outcomes.

**What would change the belief:**

| Evidence type | Threshold to shift belief |
|---|---|
| Source and operator audit | Either case cannot supply horizontal velocity with cadence no coarser than `P_f/8`, at least four inertial periods of usable support, known coordinates, and uncertainty or quality flags. |
| Held-out spectral result | Either eligible case has its dominant sealed-window velocity peak outside `0.85–1.15 |f|`. |
| Held-out rotary result | Fewer than 70% of eligible sealed windows in either case have the hemisphere-correct rotary sign. |
| Null comparison | The preregistered pair does not outperform forcing-mismatched or time-shuffled controls on the two-component held-out score. |

**Confirmation bias check:** We might dismiss a null result as “too much local
bathymetry,” “storm contamination,” “lake geometry,” or “bad damping.” Those
are valid only if encoded in the admission gate before velocity outcomes are
opened. After unsealing, they are results, not rescue clauses.

## Phase 3 — falsification tests

### Test 1 — custody and operator admission

- **Method:** Archive and metadata audit followed by a sealed eligibility run.
- **What to measure:** File identity and license; coordinate convention; local
  latitude and `f`; horizontal-velocity cadence; continuous support in units of
  inertial period `P_f = 2 pi / |f|`; gap fraction; vertical kernel; quality or
  uncertainty fields; forcing timestamps derived without candidate velocity.
- **Falsification threshold:** The candidate-pair claim is rejected before
  outcome inspection if either source is physically incompatible with the
  frozen gate: cadence `> P_f/8`, usable support `< 4 P_f`, any analysis gap
  `> P_f/4`, unknown velocity orientation, or no forcing-defined window. A
  temporarily inaccessible archive is `UNRESOLVED`.
- **Timeframe:** One custody pulse per archive, before any spectral or rotary
  outcome is calculated.

### Test 2 — sealed frequency and polarization consequence

- **Method:** Apply one versioned diagnostic to predeclared held-out windows;
  compare against time-shuffled and forcing-mismatched windows.
- **What to measure:** `r_f = |omega_peak|/|f|`; rotary spectral sign and
  fraction; uncertainty interval from window/bootstrap resampling; pair score
  fixed as the minimum of the two systems' pass fractions.
- **Falsification threshold:** The hypothesis is false if either eligible case
  has median `r_f` outside `[0.85, 1.15]`, has correct rotary sign in less than
  70% of eligible held-out windows, or the pair score exceeds neither principal
  null.
- **Timeframe:** Run once after Test 1 freezes eligible windows and hashes the
  outcome-blind manifest.

### Test 3 — forcing-specificity challenge

- **Method:** Negative-control replay using the same sensors, filters, depth
  rules, and window lengths but shifting each forcing window by at least two
  inertial periods without overlapping the declared event.
- **What to measure:** Difference in joint frequency-plus-polarization success
  between event and shifted-control windows.
- **Falsification threshold:** The causal portion is false if the lower bound of
  the resampled event-minus-control difference is `<= 0` in either system.
- **Timeframe:** Same sealed analysis release as Test 2; no control-window
  reselection after results.

**If all tests fail to falsify:** The hypothesis survives only as an Earth
rotation-turning calibration. Remaining uncertainty includes damping,
stratification, vertical-mode structure, geometry, and whether any result
transfers to zonal jets or gas-giant observations.

## Frozen null and scoring rules

**Null hypothesis:** After applying the same observation and selection
process, the Tahoe–cyclone-wake pair transfers normalized inertial frequency
and rotary sign no better than outcome-blind forcing-mismatched or time-shifted
controls.

**Positive result:** Both cases pass admission, both held-out consequences pass,
and the joint score exceeds both principal nulls.

**Partial result:** Both cases pass admission and exactly one consequence
passes, or the joint score beats only one null.

**Negative result:** Both cases pass admission but either case crosses a
falsification threshold.

**Incompatible result:** A pre-outcome physical or observation gate fails.

**Unresolved result:** Custody or metadata prevents the gate from being
evaluated without substituting an unregistered source.

## Outcome-sealing boundary

The following fields are forbidden during candidate admission: velocity power
spectrum, rotary spectrum, fitted peak frequency, polarization fraction,
event-minus-control score, and any plot derived from them. Existing source
titles and prose descriptions are known contamination and must be recorded;
they may not set thresholds or windows.

## Phase 4 — investigation sequence

1. `/discover-websearch` — verify primary archive identity, rights, metadata,
   related publication, coordinates, cadence, and instrument semantics.
2. `/discover-causal` — trace wind impulse through pressure/stratification and
   Coriolis turning to the two sealed consequences, including alternative
   causes.
3. `/discover-coherence` — compare the hypothesis, literature map, custody
   audit, and causal signal for contradictions.
4. `/discover-synthesize` — decide `PROCEED`, `PAUSE`, or `PIVOT` only after at
   least two independent signals exist.

Stop immediately if a physical falsification threshold is reached. Preserve
negative, incompatible, and unresolved outcomes.

## Amend — three sharpenings applied

1. **Narrowed:** This is one lake–ocean rotation-turning calibration, not a
   claim about all currents, all storms, zonal jets, or planets.
2. **Quantified:** Cadence, support, gap, frequency, polarization, and
   null-advantage thresholds are frozen numerically before archive inspection.
3. **Added the null:** The pair must beat identical-process time-shifted and
   forcing-mismatched controls, not merely resemble the expected result.

## Decision

`CONTRADICTED` during the public-metadata audit. The target archive title,
description, `adcp_ni.nc` filename, and associated methods already disclose the
near-inertial consequence and its filter, so the pair was not selected only
from forcing and instrument metadata. The moving ship also creates a material
space-time observation risk. This conclusion preserves the original claim and
thresholds; it does not revise them after evidence.

No candidate velocity file was opened or derived. See
[`../websearch/x01-earth-rotation-calibration-websearch-2026-08-13.md`](../websearch/x01-earth-rotation-calibration-websearch-2026-08-13.md).
