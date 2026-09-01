# ROOT-22 Plan

**Title:** Prime Root Atlas
**Position:** ROOT-22
**Status:** draft-started

## Problem

ROOT began with `sqrt(2)`, `sqrt(3)`, and `sqrt(5)`, but it has not yet stated
the general discipline for prime square roots. Prime roots are exact,
irrational, and constructible, but each prime enters geometry through a
different representation.

## Key Claim

For every prime `p`, `sqrt(p)` is irrational. Geometrically, `sqrt(p)` can be
constructed as a right-triangle hypotenuse whenever `p` is written as a sum of
two squares, as a rectangular diagonal when `p = a^2 + b^2`, or by standard
mean-proportional construction from a unit segment and length `p`.

## Methodology

1. Prove the prime-root irrationality rule.
2. Separate existence of a constructible length from a visually simple
   diagonal representation.
3. Build an atlas table for small prime roots.
4. Mark which primes are square, cube, pentagon, sum-of-squares, or
   mean-proportional examples.
5. Reject numerology and prime mysticism.

## Primary Deliverable

A working draft plus a small prime-root atlas table for `2`, `3`, `5`, `7`,
`11`, `13`, `17`, and `19`.

## Source Targets

- Euclidean construction background for mean proportional.
- Elementary number theory for irrationality of `sqrt(p)`.
- Fermat two-square theorem later, only for classifying sum-of-two-square
  representations.

## Null Fallback

If the sum-of-two-squares classification becomes too much for the first draft,
keep the atlas to theorem, construction route, and examples.

## Role-Review Gates

- Mathematical Custodian: prime-root irrationality proof is correct.
- Geometric Builder: construction route and visual representation are not
  conflated.
- Source Custodian: historical claims stay deferred unless sourced.
- Symbolic Boundary Editor: no prime mysticism.
- Portfolio Boundary Editor: no runtime dependency.

## Cross-Paper Interfaces

- Generalizes ROOT-01, ROOT-02, and ROOT-03.
- Opens later constructible-number and quadratic-field papers.
- Provides a root-atlas bridge back from the atomic sequence to ROOT's core.
