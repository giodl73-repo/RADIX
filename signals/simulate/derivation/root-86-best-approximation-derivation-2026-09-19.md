---
skill: simulate-derivation
topic: root-86-best-approximation-proof
date: 2026-09-19
steps_traced: 18
p1_errors: 0
unstated_approx: 0
---

# ROOT-86 Derivation Trace

Input: ROOT-86 draft and its argument trace. No limiting-cases skill is
available; the `sqrt(6)` first-kind counterexample is the limiting-case test.
Starting point: regular continued-fraction recurrence. Endpoint: the strict
second-kind error inequality under `0<q<q_(n+1)`.

| S-ID | From / operation | To | Type | Verification |
|---|---|---|---|---|
| S-01 | Set `p_-2=0,p_-1=1,q_-2=1,q_-1=0`; apply recurrence. | `p_0=a_0,q_0=1,p_1=a_1a_0+1,q_1=a_1`. | DEFINITION | SOUND: direct substitution. |
| S-02 | Compute `p_0q_1-p_1q_0`. | `-1`. | EXACT | SOUND: `a_0a_1-(a_1a_0+1)=-1`. |
| S-03 | Substitute recurrence in `Delta_n`. | `Delta_n=p_nq_(n-1)-p_(n-1)q_n=-Delta_(n-1)`. | EXACT | SOUND: `a_(n+1)` terms cancel. |
| S-04 | Induct from S-02/S-03. | `Delta_n=(-1)^(n+1)`, hence `|Delta_n|=1`. | EXACT | SOUND: base and sign alternation. |
| S-05 | Invert adjacent-vector matrix. | Inverse has integer entries. | EXACT | SOUND: adjugate divided by `+/-1`. |
| S-06 | Substitute complete quotient `t=alpha_(n+2)`. | `alpha=(p_(n+1)t+p_n)/(q_(n+1)t+q_n)`. | EXACT | SOUND: standard finite-prefix identity. |
| S-07 | Use `t>1`, `q_n,q_(n+1)>0`. | `H=q_(n+1)t+q_n>0`. | EXACT | SOUND: all terms positive. |
| S-08 | Form `q_n alpha-p_n` using S-06. | `e_n=t(q_np_(n+1)-p_nq_(n+1))/H`. | EXACT | SOUND: `p_nq_n` terms cancel. |
| S-09 | Form `q_(n+1)alpha-p_(n+1)`. | `e_(n+1)=(q_(n+1)p_n-p_(n+1)q_n)/H`. | EXACT | SOUND: `t` terms cancel. |
| S-10 | Compare S-08/S-09 with S-04. | Opposite signs and `|e_n|=t|e_(n+1)|>|e_(n+1)|`. | EXACT | SOUND: numerators are negatives; `t>1`. |
| S-11 | Apply S-05 to arbitrary `(p,q) in Z^2`. | `(p,q)=A(p_n,q_n)+B(p_(n+1),q_(n+1))`, `A,B in Z`. | EXACT | SOUND: unimodular basis, no reducedness condition. |
| S-12 | Read second coordinate of S-11. | `q=Aq_n+Bq_(n+1)`. | EXACT | SOUND: component equality. |
| S-13 | Subtract first coordinate from `alpha` times S-12. | `q alpha-p=Ae_n+Be_(n+1)`. | EXACT | SOUND: linearity. |
| S-14 | Assume `B>=1`, `q<q_(n+1)`. | `A<=-1` and `|q alpha-p|>=|e_n|+|e_(n+1)|`. | EXACT | SOUND: `Aq_n<0`; products have same sign. |
| S-15 | Assume `B<=-1`, `q>0`. | `A>=1` and the same strict lower bound. | EXACT | SOUND: `Aq_n=q-Bq_(n+1)>0`; products have same sign. |
| S-16 | Assume `B=0`, `q>0`. | `A>=1`; equality to `|e_n|` iff `A=1`. | EXACT | SOUND: `q=Aq_n`, both integers. |
| S-17 | Compare `sqrt(6)` to midpoint of `12/5,5/2`. | `sqrt(6)<49/20` since `6<2401/400`. | EXACT | SOUND: all quantities positive, squaring preserves order. |
| S-18 | Compare scaled `sqrt(6)` errors. | `|5sqrt(6)-12|>|2sqrt(6)-5|` because `7sqrt(6)>17`, i.e. `294>289`. | EXACT | SOUND: signs use `12/5<sqrt(6)<5/2`; squaring preserves order. |

All 18 steps are SOUND. Every step is dimensionless; no approximation or
physical assumption occurs. Sign checks S-02, S-03, S-08 through S-10, and
S-14 through S-18 passed. No P1/P2/P3 derivation fault is registered.

Targeted amendment result: no algebraic correction needed. Preserve the
midpoint and scaled-error distinction in S-17/S-18; deleting it would invite
a first-kind misreading. This trace is not public-release approval.
