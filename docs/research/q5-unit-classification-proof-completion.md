# Q(sqrt(5)) full unit-group proof completion

ROOT-92 proves in the *full* integer ring `O=Z[phi]`,
`phi=(1+sqrt(5))/2`, that every unit is uniquely `±phi^n` and that the
norm-one subgroup is `±phi^(2n)`. The key is a self-contained exact
classification of units in `[1,phi)`: conjugation bounds the integer
phi coefficient by one, and the three possible coefficients leave only
`1`. Powers of phi then rescale any positive unit into that interval.

Evidence: [private theorem draft](../../research/algebraic-worlds/publications/root-92-q5-unit-classification/draft.md),
[source custody](../../research/algebraic-worlds/publications/root-92-q5-unit-classification/sources.md),
[argument trace](../../signals/simulate/argument/root-92-q5-unit-classification-argument-2026-09-19.md),
[derivation trace](../../signals/simulate/derivation/root-92-q5-unit-classification-derivation-2026-09-19.md),
and `scripts/check-q5-unit-classification.py`.

This classifies units and their generated actions, not seeds or the number
of orbits for arbitrary `N(z)=M`. It is privately proof-complete, not
independently reviewed or approved for publication. ROOT remains private;
TRACKER's pointer is unchanged.

The later [ROOT-93 norm-orbit packet](q5-norm-orbit-proof-completion.md)
addresses that separate question for this specific full ring.
