# ROOT-87: Quadratic Worlds and Norm-Preserving Ladders

Status: private theorem plan
Track: Algebraic Worlds
Venue: internal ROOT proof packet; no journal or public-release claim

## Problem

ROOT-37 introduces `Q(sqrt(d))` and ROOT-46 sketches norm-one unit action,
but their field, norm, and visible-order boundaries remain draft-level. Give
readers one proof ladder connecting the two-coordinate field to Pell-style
integer pairs without claiming all solutions or fundamental units.

## Key claims

For nonzero squarefree integer `d != 1`, `K=Q(sqrt(d))` is a quadratic field.
Conjugation `a+b sqrt(d) -> a-b sqrt(d)` is multiplicative, and
`N(a+b sqrt(d))=a^2-db^2` is multiplicative. A nonzero element has nonzero
norm and inverse equal to conjugate divided by norm.

For positive squarefree `D>1`, work in the visible order `Z[sqrt(D)]`, not
necessarily the full ring of integers. Its units are exactly the elements of
norm `+/-1`. A norm-`1` unit acts by an invertible integer matrix preserving
each represented norm value `M`.

## Method and deliverable

Prove the identities by expansion and a rational-square contradiction for
nonzero norm. Derive the coordinate matrix and its determinant. Check
`D=2,3,5` seed/unit rows and the `Q(i)` norm comparison with exact integer
arithmetic. Deliver a reader-facing Markdown proof with a visual dependency
map and source/role review; defer PDF until the packet survives private review.

## Sources and null fallback

Use Keith Conrad's quadratic-field notes for field, conjugation, norm, and
the order/ring-of-integers distinction; independently check the ring-of-
integers case split against a University of Chicago mathematical paper. If
the full-ring distinction cannot be stated cleanly, restrict every integer
claim to `Z[sqrt(D)]` and leave maximal-order language as an explicit gate.

## Boundaries and interfaces

ROOT-37/46 supply the existing draft interfaces. ROOT-85/86's convergent rows
provide examples only, not a premise. Do not claim a fundamental unit, that
every norm equation has a seed, that one orbit contains all solutions, or that
`Z[sqrt(5)]` is the full integer ring. Keep ROOT private; no TRACKER pointer
change or public-release request.
