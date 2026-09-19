# ROOT-88 Findings

Status: private, internally proof-complete

| ID | Finding | Evidence |
|---|---|---|
| F-01 | Integral trace and norm characterize algebraic integers in each quadratic field. | Draft section 2; Chen Proposition 3.9 for monic-factor lemma. |
| F-02 | Squarefreeness bounds coordinate denominators to halves. | Draft equation (4); derivation S-06–10. |
| F-03 | The parity fork is exhaustive for positive and negative `d`. | Draft section 4; argument C-09–15. |
| F-04 | The full ring is `Z[sqrt(d)]` for `d=2,3 mod4` and `Z[(1+sqrt(d))/2]` for `d=1 mod4`. | Both inclusions in draft; Chen Proposition 3.10 and Kopper Proposition 4.6 independently agree. |
| F-05 | For `d=1 mod4`, the visible order has additive index two. | Draft section 5; `s=2omega-1`. |
| F-06 | Bounded rational-coordinate diagnostics pass for ten radicands. | `scripts/check-quadratic-integer-ring-cases.py`: 75,690 exact cases. |
| F-07 | Simulated argument and derivation traces find no P1/P2/P3 fault. | ROOT-88 files under `signals/simulate/`. |

No unique-factorization, fundamental-unit, all-orbit, symbolic, or public
release claim follows.
