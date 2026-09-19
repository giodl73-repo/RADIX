# ROOT-88: The Full Quadratic Integer Ring

Status: private theorem plan; no external release
Track: Algebraic Worlds

## Problem and key claim

ROOT-87 deliberately worked in the visible order `Z[sqrt(D)]`. Determine
exactly when that order contains every algebraic integer of `Q(sqrt(d))`, for
any nonzero squarefree integer `d != 1` (positive or negative).

The proposed theorem is `O_K=Z[sqrt(d)]` when `d=2,3 mod 4`, and
`O_K=Z[(1+sqrt(d))/2]` when `d=1 mod 4`. The latter contains the visible order
with index two. No unique-factorization or fundamental-unit claim follows.

## Method and deliverable

Use the elementary degree-two integrality criterion: a nonrational element
`a+b sqrt(d)` is integral iff its rational trace `2a` and norm `a²-db²` are
integers. State the minimal-polynomial/Gauss-lemma justification explicitly.
Then show `2b` is integral using squarefreeness, reduce the norm condition
modulo four, and prove both directions of the classification. Give exact
examples for `d=-1,-3,2,3,5` and a checker over bounded rational coordinates.
Deliver a private Markdown proof, source ledger, derivation/argument traces,
and role review.

## Source targets and null fallback

Check Chen Proposition 3.9/3.10 against Conrad's quadratic-field notes and
another university exposition. If the minimal-polynomial lemma cannot be
justified at ROOT's reader level, cite it as a named lemma and keep the
classification source-backed rather than claiming a fully self-contained
proof.

## Role gates and interfaces

Mathematical, geometric/visual, source, symbolic, and portfolio lenses apply;
biology is not implicated. ROOT-87's visible-order unit action remains valid
without alteration. The new result locates that order inside `O_K`; it does
not replace its matrix proof or imply orbit completeness. Keep ROOT private,
with no TRACKER pointer change.
