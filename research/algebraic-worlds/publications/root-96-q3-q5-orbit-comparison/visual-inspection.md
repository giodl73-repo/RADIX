# ROOT-96 visual inspection

Date: 2026-09-19
Artifact: `output/pdf/root-q3-q5-unit-orbit-comparison.pdf`
Status: pass for private rendered sample.

`pdfinfo` reports two letter-size pages. `pdftotext` contains both field
headers, unit groups and matrices, the `M=13` and `M=11` witnesses, the
one-versus-three split, and the private-use gate on both pages. Both pages
were rasterized with `pdftoppm` and visually inspected at 110 dpi. It
emitted local MiKTeX font-lookup warnings, but the generated images have
legible text, aligned cards, and no overlap or clipping.

| Page | Inspection |
|---|---|
| 1 | The full/visible rings, unit groups, norm-sign branch, and index-three visible subgroup remain visually distinct. Headers identify fields without relying on color. |
| 2 | Both finite seed algorithms and two-orbit witnesses are legible; the parity split, zero/empty cases, source pointers, and private gate are separated. |

The builder asserts displayed norms, matrices, parity cycle, basis
crosswalk, and example membership in the half-open intervals using exact
integer-radical sign tests. This is not independent mathematical or
publication review.
