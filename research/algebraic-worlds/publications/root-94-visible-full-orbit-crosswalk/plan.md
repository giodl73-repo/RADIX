# ROOT-94: Visible/full norm-orbit crosswalk at d=5

Status: private theorem plan; no external release
Claim class: mathematical theorem and exact comparison

## Problem and key claim

ROOT-93 counts norm-one unit orbits in the full ring `O=Z[phi]`, while
the earlier Pell rows use the visible order `A=Z[sqrt(5)]`. Determine
exactly how a full-ring orbit meets `A`, and how many visible-order
orbits it yields. Do not assume the full unit action preserves `A`.

## Method and deliverable

Use ROOT-92's `O^×={±phi^n}` and the parity identity
`A={a+b phi:b even}`. Reduce phi powers modulo 2 to classify `A^×`,
then reduce `N(a+b phi)` modulo 2. Multiplication by the full norm-one
generator `epsilon=phi²` cycles the three nonzero coordinate parities
and fixes `(0,0)`; its cube is the visible norm-one generator
`nu=phi^6=9+4sqrt(5)`. Combine this cycle with ROOT-93's canonical
full representatives to produce exact visible representatives and
orbit-count cases for every integer M, including M=0 and empty sets.

Deliver a private self-contained proof, exact checker, source ledger,
argument/derivation traces, findings, and simulated role review.

## Sources, fallback, and boundaries

Conrad's *Pell's Equation, I*, Example 5.6 independently identifies
`9+4sqrt(5)` as the least positive norm-one visible-order solution.
ROOT's mod-2 crosswalk is derived internally. If the residue cycle or
orbit-index proof fails, retain the unit subgroup result but do not
claim an orbit-count formula. Mathematical/source and portfolio lenses
apply. Keep ROOT private and TRACKER's pointer unchanged.
