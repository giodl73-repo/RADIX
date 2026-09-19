# Pulse 108: Quadratic Worlds Rendered Comparison

Date: 2026-09-19
Status: complete for private rendered sample

## Intent

Render ROOT-90's checked ROOT-87/88/89 reader map as a reproducible two-page
comparison without widening theorem scope or publication status.

## Result

- Added ROOT-91 plan, render design, source map, findings, visual inspection,
  role review, and two-page PDF built from an original ReportLab script.
- Applied the design review: redundant even/odd lattice labels, exact omega
  point callout, repeated basis definitions, and a distinct source/gate band.
- Inspected both rasterized pages and text extraction; no clipping, overlap,
  or missing mathematical glyph in the final render.
- Kept ROOT private and TRACKER pointer unchanged.

## Validation

- `python scripts/build-quadratic-worlds-comparison-pdf.py`.
- All four ROOT-87/88/89/90 exact checkers.
- Two-page `pdfinfo`, `pdftotext`, and full-page raster inspection.
- `git diff --check`.
