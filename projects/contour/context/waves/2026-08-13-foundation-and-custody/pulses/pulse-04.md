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

Complete as inventory; blocked for migration.

## Outcome

- 158 frozen Git blobs received raw-byte SHA-256 receipts;
- 34 ignored local data/contracts received local-only receipts and were then
  sealed into a verified independent bundle; byte
  preservation is closed, while explicit authorship/rights still blocks
  admission;
- 35 bytecode caches were identified and excluded;
- all 227 observed files have dispositions;
- 533 unique static dependency edges have classifications and zero unexplained
  paths;
- no atlas source or result file was migrated.
