# Pulse 05: Fluid method parity

## Goal

Migrate the neutral dimensional-regime method, contracts, and tests while
preserving source bytes, license, behavior, and evidence ceiling.

## Status

Parity replay complete; migration gated by Pulse 04 rights and dependency
admission.

## Completed pre-migration work

- all 39 source files have raw-Git-blob SHA-256 receipts;
- the exact frozen tree passes 28/28 discovered tests under Python 3.14.2;
- the method core is separated from planning output and publication workbench;
- the untested NumPy/xarray event-manifest path is an explicit parity gate.

## Migration gate

- confirm rights for the independently bundled 34-file atlas contract set;
- preserve root MIT notice and cross-tree provenance references;
- migrate byte-frozen method core before any CONTOUR rewrite;
- reproduce the 28-test baseline and add event-manifest coverage;
- retain “matched regime is not matched mechanism” as the evidence ceiling.
