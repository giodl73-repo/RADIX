---
skill: simulate-argument
topic: root-92-q5-unit-classification
date: 2026-09-19
claims_mapped: 16
broken_steps: 0
p1_count: 0
---

# ROOT-92 argument trace

AI-simulated specialist lenses, not human referees. Inputs: ROOT-92 plan,
draft and sources, ROOT-88/89 theorem packets, ROOT-90 source custody.
No discover-hypothesis, discover-causal, or specify-spec signal applies.

## Phase 0: commitments

Best case: ROOT-88 gives the entire integer ring and ROOT-89 its unit
criterion. Phi is a norm-minus-one unit. Every positive unit can be scaled
by a power of phi into `[1,phi)`, where conjugation bounds the integral
phi coefficient and three exact cases leave only one. This gives the full
unit group and norm parity, a genuine completion of ROOT-89's action result.

H0: this argument is structurally sound and needs no revision for private
proof-complete status. Critical path after mapping: C-06, C-07, C-10,
C-11, C-13. Inertia means retaining the unproved fundamental-unit gap.

| Gen-ID | Pre-committed generalization | Why risky |
|---|---|---|
| Gen-01 | The interval case split excludes *every* full-ring unit in `(1,phi)`. | A checked small list alone cannot prove absence universally. |
| Gen-02 | Scaling by powers of phi covers *every* unit, including negative powers and signs. | Positive examples alone do not establish global coverage. |

## Phases 1–2: claim map

| ID | Claim | Type | Depends on | CP? | Status |
|---|---|---|---|---|---|
| C-01 | `O=Z[phi]`, `phi=(1+sqrt(5))/2`. | premise | ROOT-88 | -- | verified |
| C-02 | `phi²=phi+1`, `phi'=1-phi`. | inference | C-01 | -- | verified |
| C-03 | `N(a+b phi)=a²+ab-b²`. | inference | C-02 | -- | verified |
| C-04 | In `O`, unit iff norm `±1`. | premise | ROOT-89,C-03 | -- | verified |
| C-05 | `phi` and its inverse are units; `N(phi)=-1`. | inference | C-02,C-04 | -- | verified |
| C-06 | For unit `1<=v<phi`, `|v'|=1/v<=1`. | inference | C-04 | YES | verified |
| C-07 | The integer coefficient `b` of `v=a+b phi` obeys `|b|<2`. | inference | C-01,C-02,C-06 | YES | verified |
| C-08 | `b=0` forces `a=1`. | inference | C-07 | -- | verified |
| C-09 | `b=1` admits no integer `a`. | inference | C-07 | -- | verified |
| C-10 | `b=-1` forces `a=3`, with norm 5. | inference | C-03,C-07 | YES | verified |
| C-11 | Only unit in `[1,phi)` is `1`. | conclusion | C-08,C-09,C-10 | YES | verified |
| C-12 | Every positive unit has a unique rescaling into `[1,phi)`. | inference | C-05 | -- | verified |
| C-13 | Every full-ring unit is uniquely `±phi^n`. | conclusion | C-11,C-12 | YES | verified |
| C-14 | Norm-one subgroup is `±phi^(2n)`. | conclusion | C-05,C-13 | -- | verified |
| C-15 | Norm-minus-one units have odd exponent. | conclusion | C-05,C-13 | -- | verified |
| C-16 | Unit classification does not imply one orbit or a seed for each `N(z)=M`. | boundary | C-13,ROOT-89 | -- | verified |

## Phase 3: four-specialist trace

Logician: FORM C-02/03/05/07/08/09/10/14/15 are exact identity or
interval-substitution inferences; FORM C-06 is norm/absolute-value
substitution; FORM C-11 is exhaustive disjunction elimination; FORM C-12
is the Archimedean-power interval theorem; FORM C-13 is universal
instantiation of C-11 after C-12; FORM C-16 is a scope distinction, not a
positive orbit theorem. These forms are committed and immutable.

Advocate, then Reviewer, then Chair committed the following readings in
that order. “Evidence” includes a direct proof, not merely the checker.

| ID | Advocate: minimum assumption; generalization | Reviewer: evidence and term check | Chair |
|---|---|---|---|
| C-02 | Conjugation sends sqrt(5) to minus sqrt(5); NO | Direct expansion; stable | SOUND |
| C-03 | Conjugate product expands exactly; NO | Draft (1); stable | SOUND |
| C-05 | `phi-1` is integral and inverse; NO | Product equals 1; stable | SOUND |
| C-06 | Unit norm has absolute value one; YES Gen-01 | ROOT-89 and `v>0`; stable | SOUND |
| C-07 | Triangle bound applies to both embeddings; YES Gen-01 | Exact inequality and `phi+1<2sqrt(5)`; stable | SOUND |
| C-08 | `1<=a<phi<2`; YES Gen-01 | Integer a=1 only; stable | SOUND |
| C-09 | `1-phi` strictly between -1 and 0; YES Gen-01 | Endpoint excluded; stable | SOUND |
| C-10 | `1+phi` in (2,3), `2phi` in (3,4); YES Gen-01 | a=3, norm 5; stable | SOUND |
| C-11 | Three b cases exhaust `|b|<2`; YES Gen-01 | C-08/09/10; stable | SOUND |
| C-12 | Powers of real `phi>1` straddle each positive real; YES Gen-02 | Archimedean property; negative n allowed | SOUND |
| C-13 | Rescaled unit is integral and in interval; YES Gen-02 | `phi^-1` integral, C-11/12; stable | SOUND |
| C-14 | Norm multiplicative and `N(-1)=1`; YES Gen-02 | ROOT-87/89, C-05/13; stable | SOUND |
| C-15 | Odd exponents yield -1, even yield 1; YES Gen-02 | Integer parity; stable | SOUND |
| C-16 | A group action may have many orbits or an empty set; NO | ROOT-89 explicitly limits conclusion; stable | SOUND |

The Advocate commits the key assumptions and Gen-ID scan, the Reviewer
commits those evidence tests without changing logical form, and the Chair
commits the SOUND verdicts. No source states that ROOT's particular interval
proof has been independently reviewed.

## Phase 4: fault register and CP adjacency

Fault register empty: DEF-DRIFT 0, UNSUPPORTED-GEN 0, CIRCULAR-DEP 0,
INVALID-FORM 0; no dominant class. P1=0 and P2=0, so H0 is not rejected.
Inertia—submitting this private draft without structural revision—is
defensible; external circulation is separately gated.

The adjacency search runs for every CP step, regardless of direct status:

| CP | Direct fault check | Dependency chain and faults | Verdict |
|---|---|---|---|
| C-06 | SOUND, none | C-04,C-07; none | DISCONFIRMED—chain checked |
| C-07 | SOUND, none | C-01,C-02,C-06,C-08,C-09,C-10; none | DISCONFIRMED—chain checked |
| C-10 | SOUND, none | C-03,C-07,C-11; none | DISCONFIRMED—chain checked |
| C-11 | SOUND, none | C-08,C-09,C-10,C-13; none | DISCONFIRMED—chain checked |
| C-13 | SOUND, none | C-11,C-12,C-16; none | DISCONFIRMED—chain checked |

Structural risk was concentrated where predicted: the coefficient bound,
endpoints and power rescaling. Gen-01: no fault, supported by C-06–11.
Gen-02: no fault, supported by C-12–15. Neither generalization is left to
finite enumeration.

## Phase 5: amend

No P1, P2, or P3 structural repair remains. Retain the exact endpoint
wording, negative-exponent case, and orbit boundary in later adaptations.
