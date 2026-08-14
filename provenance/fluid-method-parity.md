# Fluid Regime Method Parity Receipt

**Source commit:** `9f99dc99a1d00cb7eee1b07090154f822b6146ce`

**Source tree:** `research/fluid-regime-comparison/`

**State:** custody and source replay complete; 24-file neutral method core
migrated byte-identically

## Boundary

The source tree contains 39 tracked files. Every raw Git blob has a SHA-256
receipt in [`fluid-method-file-manifest.csv`](fluid-method-file-manifest.csv).
The tree includes method documents, calculators, validators, tests, input
contracts, planning output, and a publication workbench. Only the neutral method
core is a migration candidate; publications remain references until the method
fixed point.

## Isolated replay

The exact source tree was extracted from the commit into a temporary directory
and executed on 2026-08-13:

```text
python: 3.14.2
command: python -m unittest discover -v
tests: 28
failures: 0
errors: 0
runtime: 0.298 s
```

The discovered suite covers event-window coverage, interval propagation,
precision simulation, the regime calculator, and registry validation. It does
not test `audit_event_manifest.py`, so NumPy/xarray behavior and runtime-opened
event files remain a parity gate.

## Admission plan

1. Preserve all 39 source hashes and the root MIT notice.
2. Migrate the neutral calculator, interval propagation, registry validator,
   event coverage, their five test modules, and required input schemas before
   adapting language.
3. Replay the 28-test baseline in CONTOUR.
4. Add coverage for `audit_event_manifest.py` in an isolated pinned
   NumPy/xarray environment.
5. Reproduce generated planning output or keep it provenance-only.
6. Apply Geophysical Fluid Dynamicist, Dimensional & Numeracy, Statistical
   Falsification, Source & Provenance, and Future Maintainer roles.

Steps 1–3 are complete for the 24-file core. A separate CONTOUR test now covers
the NumPy/xarray event-manifest path using an explicit SciPy NetCDF backend.
Planning output, publication workbench, and atlas-dependent narrative remain
outside the admitted boundary.

The 28 passing tests establish source behavior, not scientific validation of a
cross-system transfer.
