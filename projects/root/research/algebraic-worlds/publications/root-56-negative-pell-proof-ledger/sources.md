# ROOT-56 Sources

Status: source-backed proof ledger

## Checked Sources

1. Jose Liberati, Tommaso Ferragut, Giacomo Micheli, and Joao Pedro P. Veiga,
   "Pell equation: A generalization of continued fraction and Chakravala
   algorithms using the LLL-algorithm," arXiv:2308.02742v3.
   - URL: https://arxiv.org/html/2308.02742v3
   - Supports: complete quotient form, recurrence for `P_n` and `Q_n`, and the
     identity `A_n^2 - d B_n^2 = (-1)^(n+1) Q_(n+1)`.
   - Use boundary: modern arXiv source, good for formula routing; ROOT should
     still check a standard textbook before final publication.

2. Filip Gawron and Tomasz Kobos, "On length of the period of the continued
   fraction of n sqrt(d)," arXiv:2106.02895v1.
   - URL: https://arxiv.org/html/2106.02895v1
   - Supports: square-root continued fractions as palindromic periodic blocks
     ending in `2a0`; uses the equivalence between negative Pell solvability
     and odd period; cites Stark, `An Introduction to Number Theory`, Theorem
     7.26.
   - Use boundary: use as a reference trail and modern confirmation, not as
     the final source for Stark's theorem until Stark is checked directly.

3. Bruce Ikenaga, "The Fermat-Pell Equation."
   - URL: https://sites.millersville.edu/bikenaga/number-theory/fermat-pell-equation/fermat-pell-equation.html
   - Supports: direct theorem statement that even period blocks negative Pell
     and odd period supplies negative-Pell convergents.
   - Use boundary: theorem orientation; not the sole publication proof source.

4. MathWorld, "Pell Equation."
   - URL: https://mathworld.wolfram.com/PellEquation.html
   - Supports: formula cross-checking for convergents and Pell identities.
   - Use boundary: translate its period indexing before using its parity
     statement.

## Source Targets

- H. Stark, `An Introduction to Number Theory`, Theorem 7.26.
- A standard continued-fraction text proving the complete-quotient return
  `Q_L = 1` in square-root period notation.
- A textbook proof that least negative-norm units occur at odd period
  endpoints.
