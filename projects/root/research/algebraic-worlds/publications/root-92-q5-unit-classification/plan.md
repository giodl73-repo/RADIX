# ROOT-92: The full unit group of Q(sqrt(5))

Status: private theorem plan; no external release
Claim class: mathematical theorem

## Problem and deliverable

ROOT-89 proves how a given unit acts in the full quadratic-integer basis,
but does not classify the units. Prove, in that basis, that with
`phi=(1+sqrt(5))/2` and `O=Z[phi]`, every unit of `O` is exactly
`±phi^n` for a unique integer `n` and a unique sign. Deduce the norm-one
subgroup `±phi^(2n)`. Deliver a self-contained private proof, exact case
checker, direct source ledger, argument/derivation traces, and role review.

## Method and null fallback

Use ROOT-88 for the full ring and ROOT-89 for the norm-unit criterion.
First check `phi^2=phi+1`, `N(phi)=-1`, and `phi^-1=phi-1`. For any unit,
choose its sign and an integer exponent so the rescaled unit is in
`[1,phi)`. Its conjugate has absolute value at most one. Bound its integer
`phi` coefficient by one and exhaust all three possibilities. If an exact
endpoint or coefficient case fails, retain the prior unit-action theorem and
do not promote a unit classification.

## Sources, review, and boundary

Check Conrad's *Dirichlet's Unit Theorem*, Example 4.15, for the independent
fundamental-unit statement, and the ROOT-90 ledger for full-ring/unit facts.
The interval proof is ROOT's own derivation. Mathematical and source custody
are required; geometry, symbolic, biological, and portfolio roles check
scope. Classifying units is not classifying orbits of arbitrary `N(z)=M`.
Keep ROOT private and do not update TRACKER's pointer.
