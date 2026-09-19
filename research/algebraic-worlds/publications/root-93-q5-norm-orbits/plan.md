# ROOT-93: Finite norm-orbit representatives in Z[phi]

Status: private theorem plan; no external release
Claim class: mathematical theorem and exact finite algorithm

## Problem and key claim

ROOT-89 gives a norm-preserving action and ROOT-92 identifies every
norm-one unit, but neither classifies the orbits of `N(z)=M`. For the
specific full ring `O=Z[phi]`, prove that every nonzero-norm solution
has one representative in a finite, explicit interval. Handle no-solution
values and `M=0` separately. This is an algorithmic orbit classification,
not a claim that every nonzero `M` has a seed or one orbit.

## Method, deliverable, null fallback

Set `epsilon=phi²=1+phi`, `N(epsilon)=1`, and `m=|M|` for `M!=0`.
After choosing sign, multiply any solution by a unique power of epsilon
to place it in `[m,m epsilon)` in the positive real embedding. Its
conjugate is at most one in absolute value, forcing `|b|<2m` for
`z=a+b phi`. Enumerate those finitely many `b`, use the exact square
discriminant `(2a+b)²=5b²+4M`, and filter by the half-open interval.
Prove uniqueness of the representative per norm-one unit orbit.

Deliver a private proof, source ledger, exact checker, argument and
derivation traces, findings, and simulated role review. If the interval
bound or uniqueness fails, retain the finite-action examples only and
do not claim an orbit classification.

## Sources, interfaces, gates

ROOT-88 supplies the full ring, ROOT-89 the action, ROOT-92 all norm-one
units. Conrad's *Pell's Equation, I* §6 corroborates the generalized-
Pell action and warns by example that some right-hand sides are empty;
ROOT supplies the new finite-representative argument in its own basis.
Mathematical/source and portfolio role gates apply. Keep ROOT private,
TRACKER's pointer unchanged, and external publication gated.
