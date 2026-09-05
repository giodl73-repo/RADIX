# Negative Pell Rendered Artifact Decision

Status: active rendered-artifact note
Owner packet: ROOT-72

## Decision

ROOT chooses a short PDF brief as the first rendered artifact for the negative
Pell period-parity theorem.

## Artifact

```text
output/pdf/root-negative-pell-period-parity-brief.pdf
```

## Rationale

PDF fits ROOT's existing visual-brief shape and avoids site deployment or
public-hosting decisions. The artifact remains private until a separate
publication or portfolio decision changes that.

## Validation

Build command:

```powershell
python scripts/build-negative-pell-brief-pdf.py
```

Visual inspection is required because this is a rendered artifact. PROOF
validation remains deferred until ROOT adopts PROOF for rendered publication
bundles.

ROOT-72 completed the required local visual inspection by rendering both PDF
pages to PNG with PyMuPDF. The artifact is readable and remains private/local.

## Boundary

No symbolic, mystical, biological, medical, fertility, pregnancy, embryology,
or developmental claim is made.
