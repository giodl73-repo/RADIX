# Dimensional Regime Comparison

## Purpose

This method asks whether flows in rivers, lakes, oceans, and giant-planet
weather layers occupy comparable nondimensional regimes. A matched regime is
not a matched mechanism: state variables, reduced equations, forcing,
boundaries, observations, and held-out consequences must still pass separately.

The neutral scientific contract is [`MODULE.md`](MODULE.md). Its independently
inspected research lineage and uninspected expansion queue are separated in
[`LITERATURE-MAP.md`](LITERATURE-MAP.md). The first attempted outcome-blind
Earth test is preserved as a failed design in
[`CALIBRATION-CONTRACT.md`](CALIBRATION-CONTRACT.md). Its corrected
development/held-out replacement is frozen in
[`CALIBRATION-CONTRACT-v1.md`](CALIBRATION-CONTRACT-v1.md).

## Custody layers

- [`upstream/`](upstream/) contains 24 byte-identical RESONANCE method artifacts
  plus the source MIT license. Do not edit this directory in place.
- [`tests/`](tests/) contains CONTOUR parity extensions, beginning with the
  previously uncovered NumPy/xarray event-manifest path.
- [`MIGRATION-RECEIPT.md`](MIGRATION-RECEIPT.md) records source and destination
  identity, tests, exclusions, and evidence ceiling.

Publication workbench documents and generated precision output have not been
migrated. They remain in the source manifest as references or replay targets.

## Validation

```powershell
Push-Location methods/dimensional-regime-comparison/upstream/analysis
python -m unittest discover -v
Pop-Location

python -m unittest discover -v methods/dimensional-regime-comparison/tests
```

The first command must retain the 28-test upstream baseline. The second tests
CONTOUR-specific parity extensions without changing frozen source bytes.
