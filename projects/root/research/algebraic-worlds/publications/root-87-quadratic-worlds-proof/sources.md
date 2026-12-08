# ROOT-87 Sources

## Checked mathematical references

| Source | Class | ROOT use | Boundary |
|---|---|---|---|
| Keith Conrad, [*Factoring in Quadratic Fields*](https://kconrad.math.uconn.edu/math5230f12/handouts/quadraticgrad.pdf), §§1–3, especially equations (2.1)–(2.3) and Theorem 3.4 | University mathematician's teaching notes | `Q(sqrt(d))`, `Z[sqrt(d)]`, conjugation, norm formula, norm multiplicativity, and the ring-of-integers distinction. | ROOT gives its own elementary proofs and does not import factorization claims. |
| Chaofan Chen, [*Rings of Integers, Gauss-Jacobi Sums, and Their Applications*](https://math.uchicago.edu/~may/REU2012/REUPapers/ChenC.pdf), Proposition 3.10 | University of Chicago research exposition | Independent check that the full ring is `Z[sqrt(d)]` for squarefree `d=2,3 mod 4`, but is larger when `d=1 mod 4`. | Used only for the order/maximal-order caution; ROOT-87 does not prove this classification. |

## Internal interfaces

- ROOT-37 gives the two-coordinate field draft and `Q(i)` comparison.
- ROOT-46 gives the visible `Z[sqrt(D)]` norm-one unit action and its
  ring-of-integers warning.
- ROOT-85's convergents for `D=2,3,5` are illustrative output rows; this
  packet proves the algebraic operation independently.

No third-party diagram or long passage is copied. Final public citation
format, rights check, independent mathematical review, and portfolio
visibility approval remain open.
