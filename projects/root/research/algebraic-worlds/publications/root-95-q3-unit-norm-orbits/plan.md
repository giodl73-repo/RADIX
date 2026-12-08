# ROOT-95: Units and fixed-norm orbits in Q(sqrt(3))

Status: private theorem plan; no external release
Claim class: mathematical theorem and exact finite algorithm

## Problem and key claim

ROOT-92–94 analyze the special full/visible order split for `d=5`.
Use `d=3` as a controlled contrast: the full ring is already
`Z[sqrt(3)]`, the negative unit norm is obstructed, and the positive
norm-one generator is `2+sqrt(3)`. Prove the complete unit group,
then classify every nonzero fixed-norm solution set into finitely
searchable unit orbits. Preserve empty and zero-norm cases.

## Method and deliverable

Use ROOT-88 for the full ring. Rule out norm `-1` modulo 3. For a
positive unit, scale by powers of `epsilon=2+sqrt(3)` into
`[1,epsilon)` and use the conjugate bound to exhaust its possible
sqrt(3) coefficient. For arbitrary M!=0, reduce each solution into
`[|M|,|M|epsilon)`, bound the coefficient by `2|M|`, and enumerate
square tests `a²=3b²+M` with exact interval comparisons.

Deliver a private reader-facing proof, source custody, exact checker,
argument and derivation traces, findings, and simulated role review.
If the interval or coefficient bound fails, retain only the unit and
action results, not a complete orbit claim.

## Sources, interfaces, and gates

Conrad's *Factoring in Quadratic Fields* anchors the full ring.
Conrad's *Pell's Equation, I* Examples 5.5 and 6.1 corroborate the
generator and norm-minus-one obstruction; *Pell's Equation, II*
Corollary 3.5 corroborates finite Pell-multiple classes. ROOT derives
the specific interval, bound, and algorithm itself. Mathematical,
source, and portfolio roles must pass; no TRACKER pointer or visibility
change is authorized.
