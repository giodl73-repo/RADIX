---
skill: simulate-argument
topic: root-86-best-approximation-proof
date: 2026-09-19
claims_mapped: 15
broken_steps: 0
p1_count: 0
---

# ROOT-86 Argument Trace

AI-simulated review roles; these are not external referees.

## Phase 0: commitments

Best case: the paper derives a strict second-kind denominator threshold from
the unimodular adjacent-convergent basis and alternating signed errors. If
sound, it explains ROOT-85's rows without extrapolating from three examples.

H0: the argument is structurally sound and needs no revision before private
proof-complete status.

Critical path: C-06, C-09, C-11, and C-14 carry the determinant, error-sign,
basis-coefficient, and exhaustive-case inferences.

| Gen-ID | Pre-committed generalization | Expected risk |
|---|---|---|
| Gen-01 | The claim holds for every irrational real `alpha`, not just the three roots. | Examples alone cannot justify universality. |
| Gen-02 | The comparison covers all integer pairs, including unreduced fractions. | A reduced-fraction-only proof could miss multiples. |

## Phases 1-2: signal and claim map

Read ROOT-86 plan/draft, ROOT-85 rows, Cornell and Ikenaga source ledgers.
The claim map below includes every load-bearing section; `CP` marks critical
path inferences.

| ID | Claim | Type | Depends on | CP |
|---|---|---|---|---|
| C-01 | Second-kind error is `|q alpha-p|`. | definition | -- | -- |
| C-02 | Ordinary distance is `|alpha-p/q|`. | definition | -- | -- |
| C-03 | The objectives differ by factor `q`. | inference | C-01,C-02 | -- |
| C-04 | Regular continued-fraction recurrence defines `p_k,q_k`. | definition | -- | -- |
| C-05 | `q_(n+1)>q_n>0` for `n>=1`. | inference | C-04 | -- |
| C-06 | Adjacent determinant is `(-1)^(n+1)`. | inference | C-04 | YES |
| C-07 | Adjacent vectors form a `Z^2` basis. | inference | C-06 | -- |
| C-08 | Tail identity holds with `t>1`, `H>0`. | inference | C-04 | -- |
| C-09 | Signed errors oppose and shrink. | inference | C-06,C-08 | YES |
| C-10 | Every candidate has unique integer `A,B`. | inference | C-07 | -- |
| C-11 | `0<q<q_(n+1)` forces opposite signs of nonzero `A,B`. | inference | C-05,C-10 | YES |
| C-12 | Nonzero `B` yields error above `|e_n|`. | inference | C-09,C-11 | YES |
| C-13 | Zero `B` yields equality only at `A=1`. | inference | C-10,C-11 | -- |
| C-14 | The three `B` cases exhaust all integer candidates. | inference | C-12,C-13 | YES |
| C-15 | The strict theorem follows for all irrational `alpha`. | conclusion | C-01,C-08,C-14 | YES |

## Phase 3A: Logician form commitments

| ID | Immutable logical form | Formal structure |
|---|---|---|
| C-03 | definition substitution | `q|alpha-p/q|=|q alpha-p|` for `q>0`. |
| C-05 | recurrence plus positivity induction | `q_(n+1)=a_(n+1)q_n+q_(n-1)>q_n` for `n>=1`. |
| C-06 | induction | Base determinant `-1`; recurrence negates it. |
| C-07 | determinant criterion | Integer matrix determinant `+/-1` has integer inverse. |
| C-08 | continued-fraction substitution | Infinite tail identity, with `t>1`. |
| C-09 | algebraic substitution | Determinant numerators differ by a minus sign; ratio of magnitudes is `t`. |
| C-10 | basis application | Apply C-07 to arbitrary `(p,q) in Z^2`. |
| C-11 | integer sign cases | `B>0` requires `A<0`; `B<0` requires `A>0`. |
| C-12 | same-sign sum | Opposite coefficient/error signs make terms share sign. |
| C-13 | scalar multiple | With `B=0`, `q>0` implies integer `A>=1`. |
| C-14 | exhaustive disjunction | Exactly one of `B>0`, `B<0`, `B=0`. |
| C-15 | universal instantiation | Arbitrary irrational `alpha`, `n>=1`, and integer pair were fixed. |

The Logician commits these forms; later reviewers do not reclassify them.

## Phase 3B: Advocate and empirical/mathematical reviewer

| ID | Advocate best reading / key assumption | Generalization | Reviewer evidence / term check |
|---|---|---|---|
| C-03 | `q>0` is stated. | no | Identity exact; metrics remain distinct. |
| C-05 | `a_k>=1`, `q_(n-1)>0` for `n>=1`. | no | Recurrence supports strict inequality. |
| C-06 | Correct base sign and one-step negation. | no | Direct expansion supports both. |
| C-07 | Absolute determinant one, not merely nonzero. | Gen-02 | Integer inverse works for all pairs. |
| C-08 | Regular infinite CF gives complete quotient `t>1`. | Gen-01 | Standard tail identity; irrationality prevents termination. |
| C-09 | `H>0` and determinant nonzero. | Gen-01 | Both stated; error sign and ratio exact. |
| C-10 | Candidate is any integer pair. | Gen-02 | C-07 covers unreduced multiples. |
| C-11 | `0<q<q_(n+1)` and positive denominators. | no | All sign implications follow. |
| C-12 | Integer nonzero coefficients have magnitude at least one. | no | Same-sign error terms give strict lower bound. |
| C-13 | Equality at `A=1` is excluded by theorem. | Gen-02 | Multiples `A>=2` are strictly worse. |
| C-14 | Three sign cases include every integer `B`. | no | No omitted case. |
| C-15 | All premises are general, not inferred from ROOT-85 examples. | Gen-01 | Universal conclusion justified by arbitrary input. |

The Advocate commits these readings. The Reviewer finds each key assumption
supported and no definition drift. The examples are diagnostic, not premises.

## Phase 3C: Chair verdicts and 15 recorded checks

All inference verdicts C-03 and C-05 through C-15 are SOUND. The 15 checks
are: metric identity, index restriction, denominator positivity, base
determinant, determinant induction, integer inverse, tail existence, tail
positivity, signed-error alternation, strict error decrease, coefficient
integrality, positive-`B` case, negative-`B` case, zero-`B` equality, and
exhaustive universal conclusion. No reviewer flag is required for private
proof-complete status.

## Phase 4: fault register and critical-path audit

Fault register: none. Counts: DEF-DRIFT 0, UNSUPPORTED-GEN 0,
CIRCULAR-DEP 0, INVALID-FORM 0. H0 is not rejected; submitting to ROOT's
private review without revision is defensible. Public release remains gated.

| CP step | Local fault check | Unconditional adjacency search | Verdict |
|---|---|---|---|
| C-06 | SOUND | C-04,C-07,C-09 checked; no fault. | DISCONFIRMED -- chain checked. |
| C-09 | SOUND | C-06,C-08,C-12 checked; no fault. | DISCONFIRMED -- chain checked. |
| C-11 | SOUND | C-05,C-10,C-12,C-13 checked; no fault. | DISCONFIRMED -- chain checked. |
| C-12 | SOUND | C-09,C-11,C-14 checked; no fault. | DISCONFIRMED -- chain checked. |
| C-14 | SOUND | C-12,C-13,C-15 checked; no fault. | DISCONFIRMED -- chain checked. |
| C-15 | SOUND | C-01,C-08,C-14 checked; no fault. | DISCONFIRMED -- chain checked. |

Structural risk was concentrated in the metric and integer-basis sign split,
not the three worked examples. Gen-01 has no fault: the proof is general.
Gen-02 has no fault: the integer basis includes unreduced pairs. Generalization
was tested explicitly and did not dominate the risk.

## Phase 5: amendments

No P1, P2, or P3 structural fix remains. Retain the explicit `n>=1` and
second-kind wording; do not shorten the proof into a claim about ordinary
distance. This trace is not a public-release approval.
