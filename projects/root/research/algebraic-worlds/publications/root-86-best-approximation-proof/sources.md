# ROOT-86 Sources

## Checked external mathematical references

| Source | Class | Claim used | Caution |
|---|---|---|---|
| [Bruce Ikenaga, *Approximation by Rational Numbers*](https://sites.millersville.edu/bikenaga/number-theory/approximation-by-rationals/approximation-by-rationals.html), Millersville University | University teaching note | Convergent recurrence, increasing denominators for `n >= 1`, adjacent determinant, and the denominator threshold for improvement in `|q alpha-p|`. | ROOT writes its own strict-uniqueness case split; the note's headline theorem states the weaker no-strict-improvement form. |
| [Gautam G. Krishnan, *Continued Fractions*](https://pi.math.cornell.edu/~gautam/ContinuedFractions.pdf), Cornell University | University teaching note | Best approximations of the second kind use `|q alpha-p|`, distinct from first-kind distance `|alpha-p/q|`. | The notes give only one direction of the second-kind characterization proof; ROOT does not rely on an unproved converse from them. |

## Internal interfaces

- ROOT-38: `sqrt(2)` recurrence and initial convergents.
- ROOT-85: `sqrt(2)`, `sqrt(3)`, and `sqrt(5)` exact rows.
- ROOT-83/84: periodicity proof and source custody, not a premise of ROOT-86's
  approximation theorem; the theorem applies to any irrational real `alpha`.

No source figure or prose is copied into ROOT-86. Final public citation format,
rights review, and portfolio approval remain open.
