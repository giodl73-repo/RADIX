---
skill: simulate-argument
topic: root-95-q3-unit-norm-orbits
date: 2026-09-19
claims_mapped: 17
broken_steps: 0
p1_count: 0
---

# ROOT-95 argument trace

AI-simulated specialist lenses, not human referees. Inputs: ROOT-95
plan, draft, sources; ROOT-88 ring theorem and ROOT-89 norm action.
No discover-hypothesis, discover-causal, or specify-spec signal applies.

## Phase 0: commitments

Best case: the full ring for d=3 is the visible order. A modular
obstruction removes norm-minus-one units, and an exact interval
lemma shows `2+sqrt(3)` is the least positive unit above one.
With all units known, a separate half-open interval and conjugate
bound give one finite-search representative per nonzero norm orbit.
This demonstrates a different branch structure from d=5.

H0: the argument is structurally sound for private proof-complete
status. Critical path after mapping: C-04, C-07, C-10, C-12, C-14.

| Gen-ID | Pre-committed generalization | Risk |
|---|---|---|
| Gen-01 | The interval excludes every unit other than one, including negative powers after rescaling. | A few small Pell rows are not a universal proof. |
| Gen-02 | The seed interval and square search cover every nonzero integer norm, including negative M and empty sets. | A bad coefficient bound or endpoint would miss an orbit. |

## Phases 1–2: claim map

| ID | Claim | Type | Depends on | CP? | Status |
|---|---|---|---|---|---|
| C-01 | Full ring is `Z[sqrt3]`, norm `a²-3b²`. | premise | ROOT-88 | -- | verified |
| C-02 | Unit iff norm `±1`. | premise | ROOT-89,C-01 | -- | verified |
| C-03 | Norm -1 impossible modulo 3. | inference | C-01 | -- | verified |
| C-04 | Every unit has norm one. | conclusion | C-02,C-03 | YES | verified |
| C-05 | `epsilon=2+sqrt3` is an integral norm-one unit. | inference | C-01 | -- | verified |
| C-06 | Unit v in `[1,epsilon)` has `0<=b<2`. | inference | C-04,C-05 | -- | verified |
| C-07 | The b=0,1 cases leave only v=1. | inference | C-06,C-01 | YES | verified |
| C-08 | Every unit is uniquely `±epsilon^n`. | conclusion | C-05,C-07 | -- | verified |
| C-09 | Unit action preserves each fixed norm M; no -M unit swap. | inference | C-04,C-08,ROOT-89 | -- | verified |
| C-10 | Every nonzero norm-M orbit meets `[m,m epsilon)` once. | inference | C-08,C-09 | YES | verified |
| C-11 | Seed conjugate satisfies `|r'|<=1`. | inference | C-10,C-01 | -- | verified |
| C-12 | Every seed has `|b|<2m`. | inference | C-11,C-05 | YES | verified |
| C-13 | `a²=3b²+M` square test is necessary and sufficient. | inference | C-01 | -- | verified |
| C-14 | Finite square and interval filters produce exactly all seeds. | conclusion | C-10,C-12,C-13 | YES | verified |
| C-15 | Seed count equals orbit count and decides emptiness. | conclusion | C-10,C-14 | -- | verified |
| C-16 | Zero fixed, M=-1 and 2 empty, M=13 two orbits. | inference | C-03,C-14 | -- | verified |
| C-17 | d=5 order/parity split does not apply to d=3. | boundary | C-01,ROOT-94 | -- | verified |

## Phase 3: four specialist commitments

Logician commits immutable FORM identifications: C-03/05/06/07/11/12/13/16
are exact modular, algebraic, or inequality deductions; C-04 is
disjunctive elimination; C-08 and C-10 use Archimedean interval
rescaling and half-open uniqueness; C-09 is norm multiplication;
C-14 is exhaustive finite search; C-15 follows by bijection;
C-17 is a scope restriction. No later role changes these forms.

Advocate commits the minimum assumptions and form-independent
generalization scan, Reviewer tests each, and Chair commits verdicts:

| ID | Advocate: assumption; generalization | Reviewer: evidence/term check | Chair |
|---|---|---|---|
| C-03 | Squares mod3 are 0,1; NO | Three residues; stable | SOUND |
| C-04 | Unit norm restricted to ±1; YES Gen-01 | ROOT-89 plus C-03; stable | SOUND |
| C-05 | Inverse 2-sqrt3 integral; NO | Product one; stable | SOUND |
| C-06 | v'=1/v positive, coefficient difference; YES Gen-01 | Exact strict inequality; stable | SOUND |
| C-07 | b=0 or1 exhaustive, endpoints checked; YES Gen-01 | Norm equation and sign; stable | SOUND |
| C-08 | epsilon powers straddle every positive real; YES Gen-01 | Archimedean property, inverse integral; stable | SOUND |
| C-09 | No norm-minus-one unit exists; NO | C-04 and norm law; stable | SOUND |
| C-10 | z!=0, signed positive, unique power interval; YES Gen-02 | m>0 and half-open interval; stable | SOUND |
| C-11 | `|N(r)|=m` and r>=m; YES Gen-02 | Exact conjugation; stable | SOUND |
| C-12 | epsilon<4, 2sqrt3>3, m>=1; YES Gen-02 | Exact bound; stable | SOUND |
| C-13 | Both signs of integer square root checked; YES Gen-02 | Direct equivalence; stable | SOUND |
| C-14 | All b in strict bound enumerated; YES Gen-02 | Square/sign/interval filters reversible; stable | SOUND |
| C-15 | Each orbit meets exactly one seed; YES Gen-02 | C-10/14; stable | SOUND |
| C-16 | Example count follows complete algorithm; NO | Checker and direct mod3; stable | SOUND |
| C-17 | No half-integral order for d=3; NO | ROOT-88; stable | SOUND |

The four commitments were made in Logician, Advocate, Reviewer, Chair
order; they are simulated lenses, not independent external review.

## Phase 4: faults and CP adjacency

Fault register empty: DEF-DRIFT 0, UNSUPPORTED-GEN 0, CIRCULAR-DEP 0,
INVALID-FORM 0; no dominant class. P1=0, P2=0, H0 not rejected.
Inertia—private proof-complete status without structural revision—is
defensible, not public-release approval.

Every CP step receives an unconditional adjacency search:

| CP | Direct | Dependencies and dependents checked; faults | Verdict |
|---|---|---|---|
| C-04 | SOUND, none | C-02,C-03,C-06,C-09; none | DISCONFIRMED—chain checked |
| C-07 | SOUND, none | C-01,C-06,C-08; none | DISCONFIRMED—chain checked |
| C-10 | SOUND, none | C-08,C-09,C-11,C-14,C-15; none | DISCONFIRMED—chain checked |
| C-12 | SOUND, none | C-05,C-11,C-14; none | DISCONFIRMED—chain checked |
| C-14 | SOUND, none | C-10,C-12,C-13,C-15,C-16; none | DISCONFIRMED—chain checked |

Structural risk was in the predicted universal interval and finite
search steps. Gen-01: no fault, C-03–08 prove the unit group. Gen-02:
no fault, C-10–15 prove coverage independent of sampled examples.

## Phase 5: amend

No P1/P2/P3 structural repair remains. Keep zero norm, empty M,
negative powers, and the absent norm-minus-one swap explicit.
