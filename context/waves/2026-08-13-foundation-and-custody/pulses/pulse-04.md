# Pulse 04: Ocean case manifest

## Goal

Expand the Planetary Fluid Atlas directory boundary into a file-level graph of
source, generated, schema, test, link, license, and preservation dependencies.

## Validation

- every candidate file has a disposition;
- outgoing dependencies are resolved or blocked explicitly;
- frozen bytes have SHA-256 receipts;
- no migration occurs before the graph closes;
- `pwsh -File tools/validate-repo.ps1`.

## Status

Pending.
