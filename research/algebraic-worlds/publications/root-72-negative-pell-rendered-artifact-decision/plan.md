# ROOT-72 Plan: Negative Pell Rendered Artifact Decision

Status: draft-started

## Question

Should the packaged negative Pell theorem become a PDF, site page, or short
visual brief first?

## Decision

Build a short PDF brief first.

ROOT already has ReportLab PDF scripts and a sellable brief pattern under
`output/pdf/`. A PDF is the lowest-friction rendered artifact that can carry
the theorem, proof map, citation block, and boundary note without introducing
site deployment or public hosting decisions.

## Validation

- Build with `python scripts/build-negative-pell-brief-pdf.py`.
- Verify the generated PDF exists under `output/pdf/`.
- Render or inspect the PDF if local rendering tools are available.
- Run `git diff --check`.

## Roles

- Mathematical Custodian: verify theorem wording and proof map.
- Source Custodian: verify citation boundaries.
- Geometric Builder: verify the PDF layout and diagram labels.
- Portfolio Boundary Editor: keep the artifact private and local.
