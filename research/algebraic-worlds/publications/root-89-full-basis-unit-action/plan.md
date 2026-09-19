# ROOT-89: Unit Actions in the Full Quadratic Integer Basis

Status: private theorem plan; no external release
Track: Algebraic Worlds

## Problem and key claim

ROOT-87 proves a norm-one matrix action only in visible `Z[sqrt(D)]`
coordinates. ROOT-88 shows that this misses half-integral algebraic integers
when squarefree `d=1 mod 4`. Adapt the action to the full basis
`1, omega=(1+sqrt(d))/2` without claiming orbit completeness.

For `k=(1-d)/4`, `omega²=omega-k`. Multiplication by `u=r+s omega` on
`z=x+y omega` has integer matrix `[[r,-ks],[s,r+s]]`, determinant
`N(u)=r²+rs+ks²`. If `N(u)=1`, this is an `SL(2,Z)` bijection on every
fixed-norm integer solution set. If `N(u)=-1`, it is an integer bijection
between the `M` and `-M` sets. No solution-existence or transitivity claim.

## Method and deliverable

Derive the matrix, norm form, adjugate inverse, and visible/full basis change.
Check `d=5` with `omega=phi`, including norm-`-1` and norm-`1` actions; check
`d=-3` as a finite-order imaginary contrast. Deliver a private reader-facing
Markdown proof, exact checker, source map, proof traces, and role review.

## Sources and null fallback

Use Chen Propositions 3.10/3.13 and Conrad's quadratic-field notes for the
ring/unit boundaries. ROOT supplies the coordinate matrix derivation. If the
full-basis matrix cannot be verified against the visible-order conjugacy,
retain only the direct expansion and label the interface open.

## Role gates and interfaces

Mathematical, geometric/visual, source, symbolic, and portfolio lenses apply;
biology does not. ROOT-87's visible-order theorem remains intact; ROOT-88
supplies the full basis. Keep ROOT private and TRACKER pointer unchanged.
