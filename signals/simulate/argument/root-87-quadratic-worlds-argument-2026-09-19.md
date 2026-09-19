---
skill: simulate-argument
topic: root-87-quadratic-worlds-proof
date: 2026-09-19
claims_mapped: 17
broken_steps: 0
p1_count: 0
---

# ROOT-87 argument trace

AI-simulated specialists, not external referees. Inputs: ROOT-87 plan,
draft, sources; ROOT-37/46 drafts; ROOT-85 example rows. No prior discover
signal applies.

## Phase 0: commitments

Best case: the two-coordinate field has multiplicative norm and inverse;
norm-one units of its visible integer order act invertibly on each fixed-norm
solution set. Three Pell-style rows follow without orbit-completeness claims.

H0: the argument is structurally sound for private proof-complete status.
Critical path after mapping: C-04, C-08, C-11, C-14, C-16.

| Gen-ID | Pre-committed generalization | Risk |
|---|---|---|
| Gen-01 | All nonzero squarefree integers `d!=1` yield this field and inverse formula. | Examples cannot prove universality. |
| Gen-02 | All norm-one units in the visible order biject every fixed-`M` solution set. | Three rows cannot prove all-unit/all-branch claim. |

## Phases 1-2: claim map

| ID | Claim | Type | Depends on | CP? | Status |
|---|---|---|---|---|---|
| C-01 | `d` is nonzero squarefree integer other than 1; `s²=d`. | premise | -- | -- | verified |
| C-02 | `s` is irrational. | inference | C-01 | -- | verified |
| C-03 | `1,s` give unique rational coordinates. | inference | C-02 | -- | verified |
| C-04 | Product coordinates are `(ac+dbe,ae+bc)`. | inference | C-01,C-03 | YES | verified |
| C-05 | Conjugation negates the second coordinate. | definition | C-03 | -- | verified |
| C-06 | Conjugation preserves products. | inference | C-04,C-05 | -- | verified |
| C-07 | Norm is `a²-db²`. | inference | C-04,C-05 | -- | verified |
| C-08 | Norm is multiplicative. | inference | C-06,C-07 | YES | verified |
| C-09 | Nonzero element has nonzero norm. | inference | C-02,C-07 | -- | verified |
| C-10 | Inverse is conjugate divided by norm. | inference | C-07,C-09 | -- | verified |
| C-11 | `Q(s)` is a field of degree two. | conclusion | C-03,C-04,C-10 | YES | verified |
| C-12 | `R=Z[sqrt(D)]` is a subring with integer norm. | inference | C-04,C-07 | -- | verified |
| C-13 | Units of `R` are exactly norm `±1` elements. | inference | C-08,C-10,C-12 | -- | verified |
| C-14 | Norm-one multiplication gives matrix `[[r,Ds],[s,r]]`. | inference | C-04,C-12 | YES | verified |
| C-15 | Matrix has determinant one and integer inverse. | inference | C-13,C-14 | -- | verified |
| C-16 | Matrix bijects each fixed-`M` integer solution set. | conclusion | C-08,C-14,C-15 | YES | verified |
| C-17 | For D=5 the full ring exceeds visible order. | inference | C-12 | -- | verified |

## Phase 3: four specialist trace

Logician's immutable form commitments: C-02/03/09 contradiction;
C-04/06/07/10/14/15 algebraic identity or substitution; C-08 commutative
regrouping; C-11 conjunction of field axioms; C-12 closure; C-13 two-way
equivalence; C-16 inverse-map bijection; C-17 explicit counterexample to
order equality. These are the FORM blocks for each inference; no later role
changes their form. I, the Logician, commit them.

The Advocate gives the minimum assumptions and scans every inference for
generalization independent of form. The Reviewer tests those committed
readings and term consistency; the Chair synthesizes. Each row is a sealed
contribution in that order.

| ID | Advocate: assumption; generalization | Reviewer: evidence, terms | Chair |
|---|---|---|---|
| C-02 | Rational square equal to integer is integer square; YES Gen-01 | Reduced-fraction argument; consistent | SOUND |
| C-03 | Irrational `s` prevents coefficient cancellation; YES Gen-01 | Direct contradiction; consistent | SOUND |
| C-04 | Distributivity and `s²=d`; YES Gen-01 | Exact expansion; consistent | SOUND |
| C-06 | Conjugate product matches product conjugate; YES Gen-01 | Exact expansion; consistent | SOUND |
| C-07 | Multiply `(a+bs)(a-bs)`; YES Gen-01 | Difference of squares; consistent | SOUND |
| C-08 | Commutativity permits regrouping; YES Gen-01 | C-04 multiplication; consistent | SOUND |
| C-09 | `d` is not rational square; YES Gen-01 | C-02; consistent | SOUND |
| C-10 | Divide by nonzero rational norm; YES Gen-01 | C-09; consistent | SOUND |
| C-11 | Closure, identity, inverses, basis suffice; YES Gen-01 | C-03/04/10; consistent | SOUND |
| C-12 | Integral coefficients remain integral; NO | C-04/07; consistent | SOUND |
| C-13 | Integer divisor of 1 is ±1; NO | Both directions in draft; consistent | SOUND |
| C-14 | Unit coefficients are integers; YES Gen-02 | Defined in R; C-04 applies | SOUND |
| C-15 | Norm-one hypothesis gives determinant 1; YES Gen-02 | Direct determinant/inverse; consistent | SOUND |
| C-16 | Integer inverse reaches all points in same fixed-M set; YES Gen-02 | C-08/15; consistent | SOUND |
| C-17 | Integral element outside R disproves equality; NO | Half-integer root of monic polynomial; consistent | SOUND |

I, the Advocate, commit these readings and generalization anchors. I, the
Reviewer, commit these evidence/term checks without changing forms or
readings. I, the Chair, commit these verdicts without introducing new checks.

## Phase 4: fault register and CP adjacency

Fault register empty. Counts: DEF-DRIFT 0, UNSUPPORTED-GEN 0, CIRCULAR-DEP 0,
INVALID-FORM 0; no dominant class. P1=0, P2=0. H0 not rejected; proceeding
privately without proof revision is defensible, not public-release approval.

Each CP step receives both a direct fault check and an unconditional adjacency
search, including all immediate dependencies and dependents:

| CP | Direct | Adjacency checked; faults | Verdict |
|---|---|---|---|
| C-04 | SOUND | C-01,C-03,C-06,C-07,C-12,C-14; none | DISCONFIRMED—chain checked |
| C-08 | SOUND | C-06,C-07,C-13,C-16; none | DISCONFIRMED—chain checked |
| C-11 | SOUND | C-03,C-04,C-10; none | DISCONFIRMED—chain checked |
| C-14 | SOUND | C-04,C-12,C-15,C-16; none | DISCONFIRMED—chain checked |
| C-16 | SOUND | C-08,C-14,C-15; none | DISCONFIRMED—chain checked |

Structural risk lay in the expected universal inverse and bijection steps;
exact identities resolve it in scope. Gen-01: no fault, C-02–11 support it.
Gen-02: no fault, C-14–16 support it. Neither generalization remains
unsupported.

## Phase 5: amend

No P1/P2/P3 structural repair. Independent math review, final citation/rights
check, and portfolio visibility approval remain process gates.
