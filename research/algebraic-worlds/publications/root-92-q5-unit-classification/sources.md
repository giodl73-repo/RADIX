# ROOT-92 source custody

Status: direct-source-checked for private research use, 2026-09-19.

| Claim | Direct anchor | Use and limit |
|---|---|---|
| `O_{Q(sqrt(5))}=Z[(1+sqrt(5))/2]` | Keith Conrad, [*Factoring in Quadratic Fields*](https://kconrad.math.uconn.edu/math5230f12/handouts/quadraticgrad.pdf), Theorem 3.4, pp. 2–3; Chaofan Chen, [*Rings of Integers, Gauss-Jacobi Sums, and Their Applications*](https://math.uchicago.edu/~may/REU2012/REUPapers/ChenC.pdf), Proposition 3.10, p. 11 | Imported through ROOT-88; no general class-number claim. |
| Full-ring unit iff norm `±1` | Conrad, same PDF, Theorems 3.8–3.9, p. 4; Chen, same PDF, Proposition 3.13, p. 13 | Imported through ROOT-89; ROOT-92 also checks `phi` directly. |
| `phi` is a fundamental unit of `Q(sqrt(5))` | Keith Conrad, [*Dirichlet's Unit Theorem*](https://kconrad.math.uconn.edu/blurbs/gradnumthy/unittheorem.pdf), Example 4.15, printed p. 13 (PDF page 13, zero-indexed 12) | Independent corroboration of the target classification. Conrad states the fact there; ROOT's interval proof supplies the self-contained argument here. |

The norm polynomial, coefficient bound, three interval cases, and
classification are ROOT's exact derivations, checked in `draft.md` and
`scripts/check-q5-unit-classification.py`. No external figure or long
passage is reproduced. University mathematical notes are not independent
review of this draft; final source/rights and human proof review remain
open for external release.
