# Negative Pell Rendered Artifact Decision

Status: PDF brief generated and visually checked
Owner: ROOT-72

## Decision

ROOT chooses a short PDF brief as the first rendered artifact for the negative
Pell period-parity theorem.

## Why PDF First

- ROOT's sellable wedge is already a PDF/visual brief format.
- Existing local scripts use ReportLab and write to `output/pdf/`.
- A PDF can be reviewed privately without creating a site or deployment.
- The theorem benefits from a two-page format: theorem/proof map first,
  attribution and appendix map second.

## Artifact

```text
output/pdf/root-negative-pell-period-parity-brief.pdf
```

## Content

The PDF includes:

- theorem statement in ROOT's full-block period convention;
- examples for `sqrt(2)` and `sqrt(14)`;
- proof-flow diagram;
- claim-boundary table;
- appendix map to ROOT-59 through ROOT-70;
- primary checked citation to Mollin/Srinivasan;
- supporting source checks and unchecked cross-check targets;
- boundary note excluding symbolic, biological, medical, fertility, pregnancy,
  embryology, and developmental claims.

## Validation Decision

This pulse creates a rendered artifact, so visual inspection is required.
PROOF integration remains deferred because ROOT has not yet adopted PROOF as a
required PDF-publication validator. ROOT-72 records this as a private rendered
brief, not a public release.

Visual QA passed on the two rendered pages generated from the PDF. Page 1 is
readable and contains the theorem/proof map. Page 2 is readable and contains
the appendix map, attribution, unchecked cross-check targets, and validation
posture.

## Boundary

This rendered artifact is mathematical only. It adds no symbolic, mystical,
biological, medical, fertility, pregnancy, embryology, or developmental claim.
