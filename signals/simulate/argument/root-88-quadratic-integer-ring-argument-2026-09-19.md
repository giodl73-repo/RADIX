---
skill: simulate-argument
topic: root-88-quadratic-integer-ring-proof
date: 2026-09-19
claims_mapped: 18
broken_steps: 0
p1_count: 0
---

# ROOT-88 argument trace

AI-simulated specialists, not external referees. Inputs: ROOT-88 plan,
sources, draft, ROOT-87 field proof, and Chen Proposition 3.9/3.10. No prior
discover signals apply.

## Phase 0: commitments

Best case: the monic minimal-polynomial criterion gives integral trace and
norm; squarefreeness limits denominators to halves; parity mod four then
exhausts the full integer ring in every quadratic field. This replaces
ROOT-87's open full-ring boundary with a proof, without adding unit or
factorization claims.

H0: the argument is sound for private proof-complete status.
Critical path after mapping: C-05, C-08, C-11, C-14, C-17.

| Gen-ID | Pre-committed generalization | Risk |
|---|---|---|
| Gen-01 | Trace-and-norm integrality test holds for every element of every stated quadratic field. | Sample elements alone cannot prove the minimal-polynomial step. |
| Gen-02 | Mod-four alternatives exhaust all algebraic integers for positive and negative squarefree `d`. | A denominator or parity case could be missed. |

## Phases 1-2: claim map

| ID | Claim | Type | Depends on | CP? | Status |
|---|---|---|---|---|---|
| C-01 | `d` nonzero squarefree, `d!=1`; `K=Q(sqrt(d))`. | premise | -- | -- | verified |
| C-02 | `a+bs` has unique rational coordinates. | premise | C-01,ROOT-87 | -- | verified |
| C-03 | Integral means root of monic integer polynomial. | definition | -- | -- | verified |
| C-04 | For `b!=0`, `P_z=t²-2at+(a²-db²)` is minimal. | inference | C-01,C-02 | -- | verified |
| C-05 | An integral `z` has integer trace and norm. | inference | C-03,C-04,monic-factor lemma | YES | verified |
| C-06 | Integer trace and norm make `z` integral. | inference | C-03,C-04 | -- | verified |
| C-07 | Rational integral elements lie in `Z`. | inference | C-03 | -- | verified |
| C-08 | Every integral `z` satisfies `2a in Z` and `d(2b)² in Z`. | inference | C-05,C-07 | YES | verified |
| C-09 | Squarefreeness forces `2b in Z`. | inference | C-01,C-08 | -- | verified |
| C-10 | Integrality iff integer `x=2a,y=2b` satisfy `x²-dy²=0 mod4`. | inference | C-05,C-06,C-09 | -- | verified |
| C-11 | If `y` even, `x` even; if `y` odd, `d=1 mod4` and `x` odd. | inference | C-01,C-10 | YES | verified |
| C-12 | For `d=2,3 mod4`, all integral elements lie in `Z[s]`. | inference | C-10,C-11 | -- | verified |
| C-13 | For `d=1 mod4`, all integral elements lie in `Z[omega]`. | inference | C-10,C-11 | -- | verified |
| C-14 | Every element of the proposed rings is integral. | inference | C-03,C-06 | YES | verified |
| C-15 | Hence formula (1) gives both full rings. | conclusion | C-12,C-13,C-14 | -- | verified |
| C-16 | For `d=1 mod4`, `s=2omega-1` embeds visible order. | inference | C-13 | -- | verified |
| C-17 | Visible order has additive index two in full ring. | inference | C-13,C-16 | YES | verified |
| C-18 | ROOT-87 matrix claims remain scoped to visible order. | conclusion | C-15,C-17,ROOT-87 | -- | verified |

## Phase 3: four specialist trace

Logician commits these immutable FORM identifications: C-04 polynomial
expansion plus irrationality; C-05 monic-factor implication; C-06 direct
definition introduction; C-07 rational-root implication; C-08 substitution;
C-09 divisibility contradiction; C-10 two-direction equivalence; C-11
exhaustive modular case split; C-12/13 case deductions; C-14 direct monic
polynomial construction; C-15 set equality from two inclusions; C-16
substitution; C-17 quotient-coset count; C-18 scope preservation. The
Logician does not evaluate evidence. I, the Logician, commit these forms.

The Advocate's minimum assumptions and generalization scan, the Reviewer's
evidence/term tests, and the Chair's bound verdicts follow in that sequence:

| ID | Advocate: assumption; generalization | Reviewer: evidence and term check | Chair |
|---|---|---|---|
| C-04 | `b!=0` makes z irrational; YES Gen-01 | ROOT-87 coordinate proof; terms stable | SOUND |
| C-05 | Monic-factor Gauss lemma applies; YES Gen-01 | Chen Prop. 3.9 states/proves it; stable | SOUND |
| C-06 | P_z is monic integral if T,N integral; YES Gen-01 | Equation (2); stable | SOUND |
| C-07 | Rational root of monic integer polynomial is integer; NO | Elementary rational-root theorem; stable | SOUND |
| C-08 | Nonrational and rational cases both covered; YES Gen-01 | C-05/07; stable | SOUND |
| C-09 | `n²|d` and d squarefree imply n=1; YES Gen-02 | Reduced fraction argument; stable | SOUND |
| C-10 | Mod-four congruence equivalent to integer norm; YES Gen-02 | Equation (5), both directions; stable | SOUND |
| C-11 | Squares mod4 only 0/1, d not 0; YES Gen-02 | Exhaustive parity cases; stable | SOUND |
| C-12 | No odd/odd pair for d=2,3; YES Gen-02 | C-11; stable | SOUND |
| C-13 | Equal parity makes `(x-y)/2` integer; YES Gen-02 | Equation (6); stable | SOUND |
| C-14 | Trace/norm of all basis combinations integral; YES Gen-02 | Exact formulas in draft; stable | SOUND |
| C-15 | Both inclusions yield equality; YES Gen-02 | C-12–14; stable | SOUND |
| C-16 | `s=2omega-1`; NO | Direct identity; stable | SOUND |
| C-17 | Odd omega coefficient is other coset; NO | Unique basis coordinates; stable | SOUND |
| C-18 | Matrix coordinates in ROOT-87 are visible-order pairs; NO | Explicit ROOT-87 scope; stable | SOUND |

I, the Advocate, commit these readings, scanning every inference independent
of logical form. I, the Reviewer, commit the tests without revising forms or
readings. I, the Chair, commit the verdicts from those sealed analyses.

## Phase 4: faults and CP adjacency

Fault register empty. DEF-DRIFT 0; UNSUPPORTED-GEN 0; CIRCULAR-DEP 0;
INVALID-FORM 0. No dominant class. P1=0 and P2=0; H0 not rejected. Inertia,
private proof-complete submission without revision, is defensible; external
release is still gated.

Every critical-path step has a direct fault check and unconditional immediate
dependency/dependent search:

| CP | Direct | Adjacency checked; faults | Verdict |
|---|---|---|---|
| C-05 | SOUND | C-03,C-04,C-08,C-10; none | DISCONFIRMED—chain checked |
| C-08 | SOUND | C-05,C-07,C-09; none | DISCONFIRMED—chain checked |
| C-11 | SOUND | C-01,C-10,C-12,C-13; none | DISCONFIRMED—chain checked |
| C-14 | SOUND | C-03,C-06,C-15; none | DISCONFIRMED—chain checked |
| C-17 | SOUND | C-13,C-16,C-18; none | DISCONFIRMED—chain checked |

Structural risk concentrated in the expected monic-factor and parity steps;
neither failed. Gen-01: no fault, C-04–08 support it. Gen-02: no fault,
C-09–15 support it. The pre-committed generalizations are proved in scope.

## Phase 5: amend

No P1/P2/P3 structural repair. Preserve the named Gauss-lemma input, the
`d!=1` restriction, and external-review/release gates in any adaptation.
