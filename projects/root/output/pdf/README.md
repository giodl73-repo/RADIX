# ROOT PDF Output

Generated PDF artifacts for sellable packet review.

Current artifact:

- `root-01-square-diagonal-sample.pdf`: one-page buyer-facing sample for the
  `Roots, Phi, and Form` packet.
- `root-visual-geometry-sample-packet.pdf`: three-page buyer-facing sample
  packet covering `sqrt(2)`, `sqrt(3)`, and phi from `sqrt(5)`.
- `root-offer-sheet.pdf`: one-page buyer-facing offer menu with options,
  test prices, boundaries, and next step.
- `root-negative-pell-period-parity-brief.pdf`: two-page rendered theorem
  brief for the proof-complete negative Pell period-parity packet.
- `root-prime-root-atlas.pdf`: two-page private atlas sheet for prime-root
  rectangle visibility and proof custody.
- `root-prime-root-buyer-sample.pdf`: two-page private buyer-facing sample for
  the source-hardened prime-root atlas.
- `root-constructible-root-boundary.pdf`: two-page private proof sample for
  constructible square roots and the `cuberoot(2)` obstruction.
- `root-constructible-root-buyer-sample.pdf`: two-page private buyer-facing
  sample for the constructible-root boundary.
- `root-continued-fractions-comparison.pdf`: two-page private comparison of
  `sqrt(2)`, `sqrt(3)`, and `sqrt(5)` periods, convergents, and integer norms.
- `root-quadratic-worlds-comparison.pdf`: two-page private comparison of the
  quadratic field, visible order, full integer ring, and unit matrices.

Build command:

```powershell
python scripts/build-root01-sample-pdf.py
python scripts/build-visual-geometry-sample-packet.py
python scripts/build-offer-sheet-pdf.py
python scripts/build-negative-pell-brief-pdf.py
python scripts/build-prime-root-atlas-pdf.py
python scripts/build-prime-root-buyer-sample-pdf.py
python scripts/build-constructible-root-boundary-pdf.py
python scripts/build-constructible-root-buyer-sample-pdf.py
python scripts/build-continued-fractions-comparison-pdf.py
python scripts/build-quadratic-worlds-comparison-pdf.py
```
