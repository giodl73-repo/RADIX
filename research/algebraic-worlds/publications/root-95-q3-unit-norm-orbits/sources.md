# ROOT-95 source custody

Status: direct-source-checked for private research use, 2026-09-19.

| Claim or context | Direct anchor | Use and limit |
|---|---|---|
| `O_{Q(sqrt(3))}=Z[sqrt(3)]` | Keith Conrad, [*Factoring in Quadratic Fields*](https://kconrad.math.uconn.edu/math5230f12/handouts/quadraticgrad.pdf), Theorem 3.4; ROOT-88 full-ring proof | The ring equality is imported; no `d=5` index-two property applies. |
| Positive norm-one generator `2+sqrt(3)` | Keith Conrad, [*Pell's Equation, I*](https://kconrad.math.uconn.edu/math3240s20/handouts/pelleqn1.pdf), Example 5.5, printed p. 7 | Independent corroboration; ROOT proves minimality by its own interval argument. |
| No integer norm-minus-one solution | Conrad, same PDF, Example 6.1, printed p. 8 | Independent corroboration of the mod-3 obstruction; ROOT includes the one-line proof. |
| Finitely many generalized Pell classes under norm-one multiplication | Keith Conrad, [*Pell's Equation, II*](https://kconrad.math.uconn.edu/blurbs/ugradnumthy/pelleqn2.pdf), Corollary 3.5, printed p. 7 | Supports the general finite-class context for `Z[sqrt(d)]`; ROOT supplies a concrete `d=3` bound and exact representative algorithm, not the source's own bound. |

ROOT's unit interval, `|b|<2|M|` bound, canonical seed interval,
square-test algorithm, and examples are internal exact derivations.
The source notes are mathematical expositions, not a human review of
ROOT's proof or publication rights clearance. No third-party figure
or long passage is reproduced.
