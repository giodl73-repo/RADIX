# ROOT-85: Continued-Fractions Comparison Sheet

Status: private artifact plan

## Problem and claim

ROOT-40 and ROOT-44 compare three square roots in draft form. ROOT-83 and
ROOT-84 now make the forward square-root periodicity proof and source custody
available. Render an exact, reader-friendly comparison without implying the
full Lagrange equivalence or a best-approximation theorem.

## Method and deliverable

Compute the first four convergents from their periodic coefficient blocks and
check each integer norm `p^2 - Dq^2`. Render a two-page private PDF: cycles and
rows on page one, recurrence, proof map, references, and gates on page two.

## Source targets and fallback

Use ROOT-38, 40, 41, 44, 83, and 84 for internal proof custody, plus ROOT-84's
checked Ikenaga, Cornell, and Nimbran/Levrie references. If rendering or exact
row validation fails, keep the Markdown comparison internal and do not mark
the pulse complete.

## Review and interfaces

Mathematical, geometric/visual, source, symbolic-boundary, and portfolio roles
must find no unresolved must-fix issue. No new dependency, public release, or
TRACKER pointer change is part of this pulse.
