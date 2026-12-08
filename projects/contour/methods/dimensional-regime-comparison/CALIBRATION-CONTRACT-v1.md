# X01 Earth Calibration Contract v1

**Contract version:** `X01-EARTH-CAL-v1`

**Status:** Stage A operator pool passed; target outcomes sealed; Stage B forcing admission pending

## Design correction

v0 is preserved in [`CALIBRATION-CONTRACT.md`](CALIBRATION-CONTRACT.md) as a
failed outcome-blind design. v1 does not pretend that Lake Tahoe is blind. It
uses Tahoe as a disclosed development anchor and makes one prospective claim
about the generically described Sicily Channel C01 archive.

| Function | Case | Allowed role |
|---|---|---|
| development anchor | `LAK-TAHOE-UPWELL-2018` | test implementation and lock conventions; never count as held out |
| held-out target | `OCE-SICILY-C01-2013` | sole prospective outcome; selected from public non-outcome metadata |
| forcing operator | `ERA5-SL-HOURLY` | select event and control windows without target velocity |

The selection receipt is
[`../../signals/discover/websearch/x01-earth-calibration-v1-candidate-websearch-2026-08-13.md`](../../signals/discover/websearch/x01-earth-calibration-v1-candidate-websearch-2026-08-13.md).
The complete falsification, event, estimator, control, and stopping rules are
in
[`../../signals/discover/hypothesis/x01-earth-calibration-v1-hypothesis-2026-08-13.md`](../../signals/discover/hypothesis/x01-earth-calibration-v1-hypothesis-2026-08-13.md).

## Frozen target gate

Before C01 velocity access, require:

1. PANGAEA DOI/file identity, rights, retrieval receipt, and local hashes;
2. deployment latitude, longitude, UTC basis, and derived local `f`;
3. direct or reversible east/north velocity axes;
4. cadence no coarser than `P_f/8`, gaps no longer than `P_f/4`, and at least
   `8 P_f` support per window;
5. a QC-admitted ADCP bin closest to 100 m and within `100 +/- 25 m`;
6. frozen quality semantics and no velocity-dependent selection;
7. at least eight ERA5-selected eligible relaxation windows; and
8. a versioned, Tahoe-tested, hashed implementation and environment.

At the published median target latitude, the derived nominal values are
`f = 8.854e-5 s^-1`, `P_f = 19.71 h`, cadence limit 2.46 h, and gap limit
4.93 h. File inspection must confirm the actual deployment latitude and apply
the formula per deployment.

## Access seal

Until the gate and implementation are frozen, access is limited to catalogue
and file identity, headers, coordinates, time variables, non-velocity
instrument attributes, and generic instrument QC flags/masks including their
values when they do not encode the target diagnostic or velocity magnitude.
Velocity arrays, outcome-tuned QC, figures, spectra, filters, peaks, rotary
products, and outcome-reporting prose are prohibited. The public conflicts in
instrument frequency and 2025 coverage must be resolved from file custody
before admission.

Opening a prohibited field closes v1 as contaminated. Failing cadence, gaps,
axes, depth, regularity, or event count closes it as `INCOMPATIBLE`. Missing
metadata that prevent a verdict close it as `UNRESOLVED`. Neither state permits
substitution of a different depth, estimator, target, or threshold.

## Sealed decision

The target must have median normalized peak frequency in `[0.85, 1.15]`,
clockwise polarization in at least 70% of eligible event windows, and a
strictly positive 95% interval for joint-pass advantage over both time-shifted
and season-matched controls. Otherwise an admitted target is `NEGATIVE` or
`PARTIAL` under the hypothesis rules.

A positive result calibrates one Earth lake-to-ocean diagnostic only. It does
not establish a shared ocean–gas-giant mechanism, promote X01 beyond L2 by
itself, or validate any morphology-based comparison.

## Next authorized work

Stage A produced 11 operator-candidate deployments in
[`C01-ADMISSION-RECEIPT.md`](C01-ADMISSION-RECEIPT.md). Retrieve ERA5 hourly
10 m wind for only those masked epochs, apply the frozen event/control selector,
and issue the complete-pair admission verdict. Do not retrieve or inspect
target velocity values.
