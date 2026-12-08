# Pulse 25: ROOT-01 sample PDF

## Goal

Create the first rendered buyer-facing artifact for ROOT: a one-page PDF sample
for the square-diagonal module.

## Changes

- Add `scripts/build-root01-sample-pdf.py`.
- Add `output/pdf/root-01-square-diagonal-sample.pdf`.
- Add `output/pdf/README.md`.
- Update packet spec and sellable position to record the PDF sample.
- Ignore `tmp/` render QA artifacts.

## Validation

- Generate PDF with `python scripts/build-root01-sample-pdf.py`.
- Render page 1 to PNG with PyMuPDF.
- Inspect rendered PNG for clipping, overlap, hierarchy, and diagram labels.
- Extract PDF text with PyMuPDF to verify content order.
- `git diff --check`

## Result

The first ROOT sellable packet now has an inspectable PDF sample. The remaining
gap is breadth: add at least two more polished modules before treating the
packet as buyer-ready.
