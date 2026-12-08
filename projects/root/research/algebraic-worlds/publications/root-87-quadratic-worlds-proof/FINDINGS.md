# ROOT-87 Findings

Status: private, internally proof-complete

| ID | Finding | Evidence |
|---|---|---|
| F-01 | For nonzero squarefree `d!=1`, `Q(sqrt(d))` has unique two-coordinate form and an explicit inverse. | Draft sections 1-2; argument C-01–11. |
| F-02 | Conjugation and norm are multiplicative by exact expansion. | Draft equations (1)-(4); derivation S-01–09. |
| F-03 | Units in visible `Z[sqrt(D)]` are precisely norm-`±1` elements. | Draft section 3; derivation S-10–11. |
| F-04 | A norm-one unit bijects the integer solutions at every fixed norm `M`, but neither seed existence nor single-orbit completeness follows. | Draft section 4; argument C-14–16. |
| F-05 | `Z[sqrt(5)]` is not the full ring of integers. | Explicit integral half-integer element; Conrad and Chen sources. |
| F-06 | D=2,3,5 and Q(i) examples pass exact arithmetic checks. | Draft sections 5-6; `scripts/check-quadratic-worlds-cases.py`. |
| F-07 | No P1/P2/P3 fault remains in simulated argument or derivation traces. | ROOT-87 signals in `signals/simulate/`. |

No maximal-order classification, fundamental-unit theorem, all-solution
classification, or public-release claim is made.
