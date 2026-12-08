# Pulse 26: Minimum sample packet

## Goal

Reach a concrete sellable position for ROOT by creating a minimum three-module
sample packet and readiness audit.

## Changes

- Add ROOT-02 and ROOT-03 buyer-facing sample modules.
- Add `scripts/build-visual-geometry-sample-packet.py`.
- Add `output/pdf/root-visual-geometry-sample-packet.pdf`.
- Add `SELLABLE_READINESS.md`.
- Update README, product plan, packet spec, sample index, and sellable position.

## Validation

- Generate PDF with `python scripts/build-visual-geometry-sample-packet.py`.
- Render all three pages to PNG with PyMuPDF.
- Visually inspect all rendered pages for clipping, overlap, hierarchy, and
  diagram labels.
- Extract PDF text with PyMuPDF and confirm all three module titles are present.
- `git diff --check`.

## Result

ROOT now has a private, buyer-call-ready position: offer, audience, packet
outline, call script, attribution boundary, three Markdown samples, and a
rendered three-page sample packet.
