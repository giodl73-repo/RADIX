---
skill: simulate-argument
topic: root-89-full-basis-unit-action
date: 2026-09-19
claims_mapped: 18
broken_steps: 0
p1_count: 0
---

# ROOT-89 argument trace

AI-simulated specialists, not external referees. Inputs: ROOT-89 plan,
sources, draft, ROOT-87/88 proof packets, Chen Propositions 3.10/3.13.
No prior discover signal applies.

## Phase 0: commitments

Best case: the full integral basis has a multiplication matrix whose
determinant is the unit norm. Invertibility over integers and norm
multiplicativity then give exact `M`/`±M` branch bijections, including
half-integral elements omitted from ROOT-87's visible order.

H0: the argument is structurally sound for private proof-complete status.
Critical path after mapping: C-05, C-08, C-12, C-14, C-16.

| Gen-ID | Pre-committed generalization | Risk |
|---|---|---|
| Gen-01 | Every full-ring norm-`±1` unit acts by an invertible integer matrix for every squarefree `d=1 mod4`. | D=5 examples alone do not prove universality. |
| Gen-02 | The action bijects entire fixed-norm sets, not just the checked seeds. | A forward map without integer inverse would be insufficient. |

## Phases 1-2: claim map

| ID | Claim | Type | Depends on | CP? | Status |
|---|---|---|---|---|---|
| C-01 | `d` squarefree, `d=1 mod4`, `d!=1`; `k=(1-d)/4`. | premise | -- | -- | verified |
| C-02 | `O_K=Z[omega]`, `omega=(1+sqrt(d))/2`. | premise | C-01,ROOT-88 | -- | verified |
| C-03 | `omega²=omega-k`, `sigma(omega)=1-omega`. | inference | C-01,C-02 | -- | verified |
| C-04 | Full-basis norm is `Q=x²+xy+ky²`. | inference | C-03 | -- | verified |
| C-05 | Multiplication by `r+s omega` has matrix `[[r,-ks],[s,r+s]]`. | inference | C-03 | YES | verified |
| C-06 | Matrix entries are integers for all ring elements. | inference | C-01,C-02,C-05 | -- | verified |
| C-07 | Its determinant is `r²+rs+ks²`. | inference | C-05 | -- | verified |
| C-08 | Determinant equals `N(u)`. | inference | C-04,C-07 | YES | verified |
| C-09 | `Q(Az)=N(u)Q(z)`. | inference | C-04,C-05,ROOT-87 | -- | verified |
| C-10 | Full-ring units are exactly norm-`±1` elements. | inference | C-02,C-03,ROOT-87 | -- | verified |
| C-11 | For norm `±1`, the inverse matrix is integral. | inference | C-05,C-08,C-10 | -- | verified |
| C-12 | Norm-one units biject each fixed-`M` set. | conclusion | C-09,C-11 | YES | verified |
| C-13 | Norm-minus-one units biject `M` and `-M` sets. | conclusion | C-09,C-11 | -- | verified |
| C-14 | `d=5` phi and phi-squared show both signs. | inference | C-04,C-05 | YES | verified |
| C-15 | Visible coordinates map by `B=[1 -1;0 2]`. | inference | C-02 | -- | verified |
| C-16 | For visible units, `A_full=B A_visible B^-1`. | inference | C-05,C-15,ROOT-87 | YES | verified |
| C-17 | `d=-3` omega action has order six. | inference | C-05 | -- | verified |
| C-18 | No unit-orbit completeness or unbounded ladder follows. | conclusion | C-12,C-13,C-17 | -- | verified |

## Phase 3: four specialist trace

Logician's immutable FORM identifications: C-03/04/05/07/08/09/11/14/15/16/17
are exact algebraic substitutions or matrix identities; C-06 is integer
closure; C-10 is a two-way equivalence; C-12/13 are inverse-map bijections;
C-18 is a limitation inferred from what the premises do not establish and
from the finite-order counterexample. I, the Logician, commit these forms;
later roles may not reclassify them.

The Advocate's minimum assumptions and form-independent generalization scan,
the Reviewer's tests, and the Chair's verdicts follow in that order:

| ID | Advocate: key assumption; generalization | Reviewer: support, term consistency | Chair |
|---|---|---|---|
| C-03 | `omega` satisfies its monic polynomial; YES Gen-01 | ROOT-88; terms stable | SOUND |
| C-04 | Conjugate is `1-omega`; YES Gen-01 | Direct expansion; stable | SOUND |
| C-05 | Product reduction uses C-03; YES Gen-01 | Direct expansion; stable | SOUND |
| C-06 | `k,r,s` integers; YES Gen-01 | C-01/02; stable | SOUND |
| C-07 | 2x2 determinant formula; YES Gen-01 | Exact calculation; stable | SOUND |
| C-08 | Norm formula and determinant match; YES Gen-01 | C-04/07; stable | SOUND |
| C-09 | Norm multiplicativity applies to full ring; YES Gen-01 | ROOT-87 field law; stable | SOUND |
| C-10 | Conjugation stays in full ring; YES Gen-01 | `sigma(r+s omega)=(r+s)-s omega`; stable | SOUND |
| C-11 | `1/N(u)=N(u)` for ±1; YES Gen-01 | Adjugate identity; stable | SOUND |
| C-12 | Integer inverse reaches every point at same M; YES Gen-02 | C-09/11; stable | SOUND |
| C-13 | Inverse also swaps -M back to M; YES Gen-02 | C-09/11; stable | SOUND |
| C-14 | Phi has norm -1, square norm +1; NO | Exact D=5 row; stable | SOUND |
| C-15 | `sqrt(d)=2omega-1`; NO | ROOT-88; stable | SOUND |
| C-16 | Visible unit coordinates have even omega coefficient; YES Gen-01 | Matrix conjugacy exact; stable | SOUND |
| C-17 | Cube of omega is -1 for d=-3; NO | Direct matrix power; stable | SOUND |
| C-18 | Bijection does not imply transitivity; NO | Logic plus finite-order example; stable | SOUND |

I, the Advocate, commit the readings and Gen-ID anchors. I, the Reviewer,
commit the tests without changing forms or readings. I, the Chair, commit
the verdicts solely from those analyses.

## Phase 4: faults and CP adjacency

Fault register empty: DEF-DRIFT 0, UNSUPPORTED-GEN 0, CIRCULAR-DEP 0,
INVALID-FORM 0; no dominant class. P1=0, P2=0, H0 not rejected. Private
proof-complete submission without revision is defensible; public release
remains separately gated.

Every CP step receives a direct check and unconditional adjacency search:

| CP | Direct | Immediate dependencies and dependents checked; faults | Verdict |
|---|---|---|---|
| C-05 | SOUND | C-03,C-06,C-07,C-09,C-11,C-14,C-16,C-17; none | DISCONFIRMED—chain checked |
| C-08 | SOUND | C-04,C-07,C-11; none | DISCONFIRMED—chain checked |
| C-12 | SOUND | C-09,C-11,C-18; none | DISCONFIRMED—chain checked |
| C-14 | SOUND | C-04,C-05; none | DISCONFIRMED—chain checked |
| C-16 | SOUND | C-05,C-15,ROOT-87; none | DISCONFIRMED—chain checked |

Risk lay in the predicted universal matrix/inverse steps, resolved by exact
identities. Gen-01: no fault, C-03–11 and C-16 support it. Gen-02: no fault,
C-12/13 support it. Neither pre-committed generalization remains unsupported.

## Phase 5: amend

No P1/P2/P3 structural repair. Retain `±M` distinction, visible/full basis
distinction, and release gates in any later adaptation.
