# ROOT-91: Quadratic Worlds Comparison Sheet

Status: private rendered-artifact plan; no new theorem or external release
Track: Algebraic Worlds

## Problem and deliverable

ROOT-90 has a source-hardened three-layer Markdown map. Render a compact
two-page PDF so a reader can see why `Q(sqrt(d))`, `Z[sqrt(d)]`, and `O_K`
are different domains, and when norm-one versus norm-minus-one unit matrices
preserve or swap fixed-norm sets. Use only checked ROOT-87/88/89 identities.

## Method

Page 1: domain ladder and an original integer-lattice diagram for `d=5`.
Show all full-ring points and distinguish the even-`y` visible-order rows;
label the basis map `a+b sqrt(5)=(a-b)+2b omega`. The diagram is a coordinate
lattice, not a geometric embedding or complete norm orbit.

Page 2: visible/full unit matrices, determinant/norm effects, exact `d=5`
crosswalk, and the finite-order `d=-3` contrast. Include source anchors,
proof-packet links in text, and a prominent private/release gate. Generate
the PDF reproducibly with ReportLab and inspect both rendered pages at full
resolution. Run all four quadratic checkers and `git diff --check`.

## Sources, fallback, and review

Source custody is ROOT-90's direct Conrad/Chen/Kopper ledger; the matrix
drawings are ROOT's own derivations. If text overflows, diagrams mislabel
subsets, or math checks fail, keep the PDF private/incomplete and fix before
marking this pulse complete. Mathematical, geometric, source, symbolic, and
portfolio roles plus a design-artifact review must reach fixed point. No
TRACKER pointer or public-visibility change.
