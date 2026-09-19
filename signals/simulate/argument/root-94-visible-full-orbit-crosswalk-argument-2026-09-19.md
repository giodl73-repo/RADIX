---
skill: simulate-argument
topic: root-94-visible-full-orbit-crosswalk
date: 2026-09-19
claims_mapped: 17
broken_steps: 0
p1_count: 0
---

# ROOT-94 argument trace

AI-simulated specialist lenses, not human referees. Inputs: ROOT-94 plan,
draft and source map; ROOT-88/89 order and action; ROOT-92/93 unit and
full-orbit theorems. No discover-hypothesis, discover-causal, or
specify-spec signal applies.

## Phase 0: commitments

Best case: membership in the visible order is an even-phi-coefficient
condition. The full units have a three-step parity cycle, so visible
units are every third power. The full norm-one action also cycles the
three nonzero coordinate parities; odd-norm full orbits meet the visible
order in one residue class, while nonzero multiple-of-four orbits lie
entirely there and split into three orbits for the smaller visible
unit group. ROOT-93's finite seeds then give an explicit crosswalk.

H0: the argument is structurally sound for private proof-complete
status. Critical path after mapping: C-05, C-09, C-11, C-13, C-15.

| Gen-ID | Pre-committed generalization | Risk |
|---|---|---|
| Gen-01 | The unit parity cycle classifies every visible-order unit, including inverse powers. | A few positive powers would not prove the whole group. |
| Gen-02 | The one-versus-three orbit split holds for every represented nonzero norm, not just examples. | Stabilizers or a wrong residue action could change the count. |

## Phases 1–2: claim map

| ID | Claim | Type | Depends on | CP? | Status |
|---|---|---|---|---|---|
| C-01 | `A=Z[sqrt5]={a+bphi:b even}`. | premise | ROOT-88/89 | -- | verified |
| C-02 | `O^×={±phi^n}`, norm-one `U_O={±phi^(2n)}`. | premise | ROOT-92 | -- | verified |
| C-03 | `phi³=1+2phi≡1 mod2O`. | inference | C-01,C-02 | -- | verified |
| C-04 | Phi powers have three parity states, also for negative n. | inference | C-03 | -- | verified |
| C-05 | `A^×={±phi^(3n)}` and `U_A={±phi^(6n)}`. | conclusion | C-01,C-02,C-04 | YES | verified |
| C-06 | `nu=phi^6=9+4sqrt5`; `[U_O:U_A]=3`. | inference | C-05 | -- | verified |
| C-07 | `Q(a,b) mod2` is zero only for `(0,0)`. | inference | ROOT-89 | -- | verified |
| C-08 | Even represented M is divisible by four and all solutions are visible. | inference | C-01,C-07 | -- | verified |
| C-09 | M congruent 2 mod4 has no full or visible solutions. | conclusion | C-08 | YES | verified |
| C-10 | Epsilon multiplication has a three-cycle on nonzero parities. | inference | ROOT-89,C-02 | -- | verified |
| C-11 | Each odd-norm full orbit meets A in exactly one exponent class mod3. | inference | C-07,C-10 | YES | verified |
| C-12 | Each nonzero even-norm full orbit lies wholly in A. | inference | C-08,C-10 | -- | verified |
| C-13 | The visible orbit count is one or three per nonempty full orbit. | conclusion | C-05,C-11,C-12 | YES | verified |
| C-14 | ROOT-93 seeds R_M give T_M by three powers and even-b filtering. | inference | C-01,C-06,C-13,ROOT-93 | -- | verified |
| C-15 | T_M is exactly one representative per visible orbit. | conclusion | C-13,C-14 | YES | verified |
| C-16 | M=0 is one fixed orbit; S_4k=2S_k in the full ring. | inference | C-07,C-08 | -- | verified |
| C-17 | No universal existence or same split in other orders is claimed. | boundary | C-01,C-13 | -- | verified |

## Phase 3: four specialist commitments

Logician commits immutable FORM identifications: C-03/04/06/07/08/10/16
are exact algebraic or finite residue calculations; C-05 is subgroup
intersection; C-09 is contradiction from parity; C-11/12 are orbit
membership under a residue action; C-13 is orbit-stabilizer/coset
count for a free nonzero action; C-14/15 are exhaustion by ROOT-93's
canonical seeds; C-17 is a scope restriction. Later lenses do not
reclassify these forms.

Advocate commits minimum assumptions and the generalization scan;
Reviewer tests them; Chair synthesizes in this order:

| ID | Advocate: assumption; generalization | Reviewer: evidence and term check | Chair |
|---|---|---|---|
| C-03 | Phi recurrence; NO | Direct identity; stable | SOUND |
| C-04 | Phi invertible mod2 and cube identity; YES Gen-01 | `N(phi)` odd, three distinct states; stable | SOUND |
| C-05 | Full unit group exhaustive and membership even b; YES Gen-01 | ROOT-92 and C-01/04; stable | SOUND |
| C-06 | Norm sign parity and cube; NO | Exact powers; stable | SOUND |
| C-07 | Check all four F2 pairs; YES Gen-02 | Direct table; stable | SOUND |
| C-08 | Even a,b imply norm multiple four; YES Gen-02 | Homogeneous quadratic norm; stable | SOUND |
| C-09 | Norm 2 mod4 contradicts C-08; YES Gen-02 | Direct; stable | SOUND |
| C-10 | Epsilon matrix from ROOT-89; YES Gen-02 | Three-state multiplication; stable | SOUND |
| C-11 | Only one nonzero vector has even b; YES Gen-02 | C-07/10; stable | SOUND |
| C-12 | Zero vector fixed by linear map; YES Gen-02 | C-08/10; stable | SOUND |
| C-13 | Nonzero solution has trivial multiplicative stabilizer; YES Gen-02 | Field cancellation and index three; stable | SOUND |
| C-14 | ROOT-93 gives unique full seed; YES Gen-02 | Three consecutive powers exhaust residues; stable | SOUND |
| C-15 | Distinct full seeds and visible cosets remain distinct; YES Gen-02 | ROOT-93 uniqueness and C-13; stable | SOUND |
| C-16 | Zero norm only zero, scaling norm by four; NO | Direct field and norm laws; stable | SOUND |
| C-17 | Scope is d=5 full/visible pair; NO | Explicit; stable | SOUND |

Logician, Advocate, Reviewer, and Chair each commit their stated layer;
these are AI-simulated review lenses, not external approval.

## Phase 4: faults and CP adjacency

Fault register empty: DEF-DRIFT 0, UNSUPPORTED-GEN 0, CIRCULAR-DEP 0,
INVALID-FORM 0; no dominant class. P1=0, P2=0, H0 not rejected.
Inertia—private proof-complete status without structural revision—is
defensible; external release remains separately gated.

Every CP step gets an unconditional adjacency search:

| CP | Direct | Dependencies and dependents checked; faults | Verdict |
|---|---|---|---|
| C-05 | SOUND, none | C-01,C-02,C-04,C-06,C-13; none | DISCONFIRMED—chain checked |
| C-09 | SOUND, none | C-08,C-17; none | DISCONFIRMED—chain checked |
| C-11 | SOUND, none | C-07,C-10,C-13; none | DISCONFIRMED—chain checked |
| C-13 | SOUND, none | C-05,C-11,C-12,C-14,C-15,C-17; none | DISCONFIRMED—chain checked |
| C-15 | SOUND, none | C-13,C-14; none | DISCONFIRMED—chain checked |

Structural risk lay in the predicted unit index and residue-cycle
generalization, resolved by the full unit theorem and exhaustive F2
calculation. Gen-01: no fault, C-03–05 prove all exponents. Gen-02:
no fault, C-07–15 prove all represented nonzero norms without using
finite samples as universal evidence.

## Phase 5: amend

No P1/P2/P3 structural repair remains. Keep M=0 separate, and never
replace the visible action with the full action in later prose.
