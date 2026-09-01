# ROOT-24 Plan

**Title:** Mean-Proportional Prime Roots
**Position:** ROOT-24
**Status:** draft-started

## Problem

ROOT-23 classified which prime roots appear as integer-sided rectangle
diagonals. The non-rectangle rows still need a precise construction route so
they do not look less geometric.

## Key Claim

For any positive length `p`, the geometric mean between `1` and `p` has length
`sqrt(p)`. A semicircle construction on a segment split into lengths `1` and
`p` constructs that mean proportional exactly.

## Methodology

1. Draw a segment of length `1 + p`.
2. Split it into adjacent parts `1` and `p`.
3. Draw the semicircle on the whole segment.
4. Raise a perpendicular at the split point to meet the semicircle.
5. Use the right-triangle altitude theorem to prove the height has length
   `sqrt(p)`.

## Primary Deliverable

A working draft plus one SVG construction diagram for `sqrt(7)` as the first
non-rectangle prime example.

## Source Targets

- Euclidean geometric-mean / mean-proportional construction references before
  publication.
- ROOT-22 for prime-root atlas context.
- ROOT-23 for the rectangle-diagonal classification.

## Null Fallback

If publication requires classical source precision, keep the construction as a
modern theorem-and-diagram proof and defer historical Euclid claims.

## Role-Review Gates

- Mathematical Custodian: altitude theorem proof is correct.
- Geometric Builder: diagram labels segment parts and constructed height.
- Source Custodian: historical mean-proportional claims stay source-targeted.
- Symbolic Boundary Editor: no hierarchy or mysticism attached to
  non-rectangle primes.
- Portfolio Boundary Editor: no new dependency.

## Cross-Paper Interfaces

- Completes ROOT-22 placeholder route for `sqrt(7)`, `sqrt(11)`, and `sqrt(19)`.
- Complements ROOT-23 rectangle-diagonal classification.
- Opens later constructible-number papers.
