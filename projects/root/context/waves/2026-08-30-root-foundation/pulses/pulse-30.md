# Pulse 30: Offer sheet

## Goal

Add a concise offer sheet so a prospect can see the ROOT Visual Geometry Brief
options, price hypotheses, boundaries, and next step without reading internal
templates.

## Changes

- Add `docs/sellable/offer-sheet.md`.
- Add `scripts/build-offer-sheet-pdf.py`.
- Add `output/pdf/root-offer-sheet.pdf`.
- Link the offer sheet from readiness, product plan, packet spec, and output
  docs.

## Validation

- Generate PDF with `python scripts/build-offer-sheet-pdf.py`.
- Render page 1 to PNG with PyMuPDF.
- Inspect rendered page for clipping, overlap, hierarchy, and price readability.
- Extract PDF text with PyMuPDF and confirm offer sections are present.
- `git diff --check`.

## Result

ROOT now has a sendable sample packet and a sendable offer sheet.
