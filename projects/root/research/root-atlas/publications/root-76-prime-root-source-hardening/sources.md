# ROOT-76 Sources

Status: source hardening ledger

## Checked Sources

| Source | Use | Status |
|---|---|---|
| Keith Conrad, "The Gaussian Integers" | Gaussian norm, divisibility, division algorithm, Bezout, unique factorization, and prime/sum-of-two-squares classification. | checked |
| Keith Conrad, "When is -1 a square modulo primes?" | Wilson theorem and the criterion for `-1` to be a square modulo an odd prime. | checked |
| Keith Conrad, "Sums of Two Squares and Lattices" | Independent statement of Fermat's two-square theorem and comparison of proof routes. | checked |
| MIT OCW RES.18-012, Lecture 14: Number Fields | Cross-check for Gaussian prime classification and sum-of-squares corollary. | checked |
| Cambridge Core / Mathematical Association of America, Underwood Dudley, "Wilson's Theorem," in `A Guide to Elementary Number Theory` | Formal chapter-level reference for Wilson's theorem. | bibliographic check |

## URLs

- https://kconrad.math.uconn.edu/blurbs/ugradnumthy/Zinotes.pdf
- https://kconrad.math.uconn.edu/blurbs/ugradnumthy/minus1squaremodp.pdf
- https://kconrad.math.uconn.edu/blurbs/ugradnumthy/Picksumofsq.pdf
- https://ocw.mit.edu/courses/res-18-012-algebra-ii-student-notes-spring-2022/mit18_702s22_lect14.pdf
- https://www.cambridge.org/core/books/abs/guide-to-elementary-number-theory/wilsons-theorem/5EC80E0D668350257AEF0D1A446B1C1F

## Source Map

| ROOT claim | Source support |
|---|---|
| `N(a + bi) = a^2 + b^2` and norm multiplicativity | Conrad, "The Gaussian Integers," Section 1. |
| Divisibility by an ordinary integer in `Z[i]` means coordinate divisibility | Conrad, "The Gaussian Integers," Theorem 2.3. |
| Division algorithm in `Z[i]` | Conrad, "The Gaussian Integers," Theorem 3.1. |
| Bezout and Euclid-style divisibility in `Z[i]` | Conrad, "The Gaussian Integers," Section 5. |
| Unique factorization in `Z[i]` | Conrad, "The Gaussian Integers," Theorem 6.6. |
| `p == 3 mod 4` obstruction | Conrad, "The Gaussian Integers," Corollary 9.4. |
| `p = 2 or p == 1 mod 4` iff `p = a^2 + b^2` | Conrad, "The Gaussian Integers," Theorem 9.6. |
| Wilson theorem | Conrad, "When is -1 a square modulo primes?", Theorem 1; Dudley/Cambridge chapter. |
| `-1` square modulo odd prime iff `p == 1 mod 4` | Conrad, "When is -1 a square modulo primes?", Theorem 3. |
| Gaussian-prime cross-check | MIT OCW Lecture 14, Theorem 14.1 and Corollary 14.2. |

## Source Decision

ROOT-76 closes the major source-custody gap for the private prime-root theorem
packet. The theorem may now be labeled source-hardened for private
publication-facing use.

Final public release still requires:

- final proof-polish review of ROOT's own exposition;
- final citation formatting;
- rights/licensing review for any quoted or adapted material;
- portfolio visibility approval.
