# Pulse 24: ROOT-01 sellable sample

## Goal

Turn ROOT-01 into the first inspectable buyer-facing sample module for the
`Roots, Phi, and Form` packet.

## Changes

- Add `docs/sellable/samples/root-01-square-diagonal-sample.md`.
- Add sample-folder README.
- Add `docs/sellable/attribution-notes.md`.
- Update packet spec to mark ROOT-01 as sample-ready.
- Update sellable position with current sample evidence.
- Update ROOT-01 source tasks and review notes to point at the sample layer.

## Boundary

This pulse does not make ROOT public and does not declare the full packet ready
to sell. It creates the first concrete sample artifact for buyer validation.

## Validation

- `git diff --check`
- SVG XML parse for `unit-square-diagonal.svg`
- sample-positioning scan for public-release, numerology, medical, and
  historical-overclaim terms
