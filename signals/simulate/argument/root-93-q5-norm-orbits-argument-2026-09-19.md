---
skill: simulate-argument
topic: root-93-q5-norm-orbits
date: 2026-09-19
claims_mapped: 17
broken_steps: 0
p1_count: 0
---

# ROOT-93 argument trace

AI-simulated specialists, not independent referees. Inputs: ROOT-93 plan,
draft and sources; ROOT-89 action and ROOT-92 complete unit group. No
discover-hypothesis, discover-causal, or specify-spec signal applies.

## Phase 0: commitments

Best case: the known norm-one group acts on every fixed norm set. Scaling
each nonzero solution into a half-open real interval gives one orbit
representative. Conjugation bounds its integral phi coefficient, and a
perfect-square/parity test exhausts those finitely many candidates. The
result decides existence and counts orbits in this full ring, without
claiming all right-hand sides are represented.

H0: the argument is structurally sound for private proof-complete status.
Critical path after mapping: C-05, C-06, C-09, C-11, C-13.

| Gen-ID | Generalization | Risk |
|---|---|---|
| Gen-01 | Every nonzero-norm solution, not just sampled solutions, has one interval representative. | A finite checker cannot show global coverage or uniqueness. |
| Gen-02 | The square/parity search is exhaustive for every nonzero integer M. | A missed sign, parity, endpoint, or coefficient could lose a seed. |

## Phases 1–2: claim map

| ID | Claim | Type | Depends on | CP? | Status |
|---|---|---|---|---|---|
| C-01 | `O=Z[phi]`, `Q=a²+ab-b²`. | premise | ROOT-88/89 | -- | verified |
| C-02 | `epsilon=phi²=1+phi>1`, norm one. | inference | C-01,ROOT-92 | -- | verified |
| C-03 | `U_1={±epsilon^n}` is the entire norm-one group. | premise | ROOT-92 | -- | verified |
| C-04 | `U_1` preserves each `S_M`. | inference | C-01,C-03,ROOT-89 | -- | verified |
| C-05 | For M nonzero, sign and a unique exponent place each z in `[m,m epsilon)`. | inference | C-02,C-04 | YES | verified |
| C-06 | Two seeds in one orbit must be the same. | inference | C-03,C-05 | YES | verified |
| C-07 | A seed's conjugate has `|r'|<=1`. | inference | C-01,C-05 | -- | verified |
| C-08 | Every seed has `|b|<2m`. | inference | C-02,C-07 | -- | verified |
| C-09 | The bound is uniform for all integer M!=0. | inference | C-08 | YES | verified |
| C-10 | `(2a+b)²=5b²+4M`. | inference | C-01 | -- | verified |
| C-11 | Square/parity/interval filters produce exactly all seeds. | inference | C-05,C-09,C-10 | YES | verified |
| C-12 | Seed set empty iff S_M empty. | conclusion | C-05,C-11 | -- | verified |
| C-13 | Seed count equals orbit count. | conclusion | C-06,C-11 | YES | verified |
| C-14 | S_0 is singleton {0}. | inference | C-01 | -- | verified |
| C-15 | M=2 is empty, M=11 has two seeds. | inference | C-11 | -- | verified |
| C-16 | Phi maps S_M to S_-M, not S_M for M!=0. | inference | C-01,ROOT-89 | -- | verified |
| C-17 | The result is specific to full Z[phi], not all quadratic orders. | boundary | C-01,C-03 | -- | verified |

## Phase 3: four specialist commitments

Logician, immutable FORM identifications: C-02/07/08/10/14/15/16 are
exact algebraic or inequality substitutions; C-04 is norm
multiplicativity; C-05 is Archimedean interval rescaling; C-06 is
interval disjointness plus C-03; C-09 is universal quantification of
a bound conditional only on m>=1; C-11 is exhaustive finite case
enumeration; C-12/13 are two-way consequences; C-17 is a scope limit.
No later specialist reclassifies these forms.

Advocate's minimum assumptions and generalization scan were committed
before Reviewer's evidence tests; Chair then synthesized verdicts:

| ID | Advocate: needed assumption; generalization | Reviewer: evidence/term check | Chair |
|---|---|---|---|
| C-02 | Phi identities and positivity; NO | ROOT-92; stable | SOUND |
| C-04 | Norm multiplicativity; YES Gen-01 | ROOT-89; stable | SOUND |
| C-05 | Powers of epsilon straddle every positive real, inverse integral; YES Gen-01 | Archimedean property and ROOT-92; stable | SOUND |
| C-06 | Complete unit group and half-open interval; YES Gen-01 | ROOT-92 and direct ratio bound; stable | SOUND |
| C-07 | `|N(r)|=m`, `r>=m`; YES Gen-02 | Exact division; stable | SOUND |
| C-08 | Triangle bound, epsilon<3, sqrt5>2; YES Gen-02 | Exact strict chain; stable | SOUND |
| C-09 | m>=1 is only size premise; YES Gen-02 | C-08 holds all m in Z positive; stable | SOUND |
| C-10 | Completing square has factor 4; YES Gen-02 | Direct expansion; stable | SOUND |
| C-11 | Both signed square roots and parity checked; YES Gen-02 | Finite algorithm reverses C-10 and checks interval; stable | SOUND |
| C-12 | Every orbit reaches a seed; YES Gen-01 | C-05/11; stable | SOUND |
| C-13 | Distinct seeds cannot share an orbit; YES Gen-01 | C-06/11; stable | SOUND |
| C-14 | Field has no zero divisors; NO | `zz'=0` implies z=0; stable | SOUND |
| C-15 | Search complete and modulo-2 obstruction; NO | Exact checker plus direct modular proof; stable | SOUND |
| C-16 | Phi norm is -1; NO | ROOT-89/92; stable | SOUND |
| C-17 | No other ring imported; NO | Explicit scope; stable | SOUND |

Logician commits the listed forms; Advocate commits the key assumptions
and Gen-ID scan; Reviewer commits the evidence/term checks; Chair commits
the SOUND verdicts. None is an external human review.

## Phase 4: faults and critical-path adjacency

Fault register empty: DEF-DRIFT 0, UNSUPPORTED-GEN 0, CIRCULAR-DEP 0,
INVALID-FORM 0; no dominant class. P1=0 and P2=0: H0 not rejected.
Inertia—private internal completion without structural revision—is
defensible, not approval for public submission.

Each CP step receives an unconditional adjacency audit:

| CP | Direct | Dependencies and dependents checked; faults | Verdict |
|---|---|---|---|
| C-05 | SOUND, none | C-02,C-04,C-06,C-07,C-11,C-12; none | DISCONFIRMED—chain checked |
| C-06 | SOUND, none | C-03,C-05,C-13; none | DISCONFIRMED—chain checked |
| C-09 | SOUND, none | C-08,C-11; none | DISCONFIRMED—chain checked |
| C-11 | SOUND, none | C-05,C-09,C-10,C-12,C-13,C-15; none | DISCONFIRMED—chain checked |
| C-13 | SOUND, none | C-06,C-11; none | DISCONFIRMED—chain checked |

Structural risk was exactly in global reduction and exhaustive search,
not in the finite examples. Gen-01: no fault, supported by C-03–06 and
C-12–13. Gen-02: no fault, supported by C-07–11. No pre-committed
generalization rests on checker output alone.

## Phase 5: amend

No P1/P2/P3 structural repair remains. Preserve the M!=0 condition,
half-open endpoint, signed-square-root parity, and distinct ±M branches.
