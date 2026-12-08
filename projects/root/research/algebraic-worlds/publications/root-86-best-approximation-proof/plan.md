# ROOT-86: Best Approximation of the Second Kind

Status: private theorem plan
Track: Algebraic Worlds / continued fractions
Venue: internal ROOT proof packet; no journal or public-release claim

## Problem

ROOT-85 displays convergents but does not yet explain the exact sense in which
they are optimal. The phrase "best approximation" is ambiguous: ordinary
distance `|alpha-p/q|` and scaled error `|q alpha-p|` are different objectives.

## Key claim

For an irrational real `alpha` with regular simple continued-fraction
convergents `p_n/q_n`, and `n >= 1`, every integer pair `(p,q)` with
`0 < q < q_(n+1)` other than `(p_n,q_n)` has
`|q alpha-p| > |q_n alpha-p_n|`. This is a second-kind statement only.

## Method and deliverable

Derive the adjacent-convergent determinant from the recurrence. Use the
complete-quotient identity to prove consecutive signed errors have opposite
signs and strictly decreasing magnitude. Express each integer pair in the
unimodular basis of two adjacent convergents; split by the sign of the second
basis coefficient. Deliver a self-contained Markdown theorem and a compact
sign-case visual table. Check `sqrt(2)`, `sqrt(3)`, and `sqrt(5)` against the
ROOT-85 rows with high-precision arithmetic as a secondary diagnostic.

## Sources and null fallback

Check Cornell's continued-fractions notes and Millersville's approximation
notes, then map claims to ROOT-38, ROOT-85, and the new proof. If any strict
inequality or index boundary fails, narrow to the weaker no-better-before-
`q_(n+1)` statement and mark strict uniqueness unresolved.

## Review and interfaces

Mathematical, geometric/visual, source, symbolic, and portfolio roles review
the exact claim. Keep the first-kind metric, full Lagrange theorem, public
release, and TRACKER pointer changes out of scope. ROOT-85 remains a private
comparison artifact; ROOT-86 explains its approximation mechanism.
