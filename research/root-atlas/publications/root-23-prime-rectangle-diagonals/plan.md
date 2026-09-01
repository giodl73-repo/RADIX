# ROOT-23 Plan

**Title:** Prime Rectangle Diagonals
**Position:** ROOT-23
**Status:** draft-started

## Problem

ROOT-22 showed that prime roots share an irrationality theorem but differ in
their first visual representation. The next question is narrower: which prime
roots can appear as diagonals of integer-sided rectangles?

## Key Claim

A prime root `sqrt(p)` is the diagonal of an integer-sided rectangle exactly
when `p = a^2 + b^2` for whole numbers `a` and `b`. For odd primes, Fermat's
two-square theorem classifies this as `p == 1 mod 4`. The prime `2` is the
special even case `2 = 1^2 + 1^2`.

## Methodology

1. Translate rectangle diagonal into the equation `p = a^2 + b^2`.
2. Prove the easy obstruction: an odd prime `p == 3 mod 4` cannot be a sum of
   two squares.
3. State the converse as Fermat's two-square theorem without proving it here.
4. Build a small atlas table for prime roots through `47`.
5. Keep representation classification separate from symbolic interpretation.

## Primary Deliverable

A working draft plus a small classification figure/table for prime rectangle
diagonals.

## Source Targets

- Elementary number theory references for Fermat's two-square theorem.
- ROOT-22 for the prime-root atlas framing.
- Pythagorean theorem route from ROOT-01/02.

## Null Fallback

If publication needs a full proof of Fermat's theorem, ROOT-23 remains a
classification note and opens a later proof paper.

## Role-Review Gates

- Mathematical Custodian: theorem statement and obstruction proof are correct.
- Geometric Builder: rectangle condition is clearly tied to `a^2 + b^2`.
- Source Custodian: Fermat theorem is cited before publication.
- Symbolic Boundary Editor: no prime-code or prime-personality claims.
- Portfolio Boundary Editor: no new dependency.

## Cross-Paper Interfaces

- Deepens ROOT-22.
- Opens later papers on constructible numbers, Gaussian integers, and quadratic
  fields.
