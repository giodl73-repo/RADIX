# ROOT-55 Sources

Status: source notes started

## Checked Sources

1. Eric W. Weisstein, "Pell Equation," MathWorld.
   - URL: https://mathworld.wolfram.com/PellEquation.html
   - Supports: continued-fraction recurrence, determinant identity, Pell norm
     identity, and a negative-Pell period criterion.
   - Use boundary: MathWorld's negative-Pell period statement uses an `r`
     indexing convention that must be translated to ROOT's `L` convention.

2. Bruce Ikenaga, "The Fermat-Pell Equation."
   - URL: https://sites.millersville.edu/bikenaga/number-theory/fermat-pell-equation/fermat-pell-equation.html
   - Supports: theorem statement connecting period parity to the solvability
     of `x^2 - D y^2 = -1`, plus examples.
   - Use boundary: university lecture notes are useful theorem orientation, but
     a later publication proof still needs either stronger source support or a
     complete internal proof.

3. Chi-Yu Chiang, Ming-Hsuan Kong, Yuchen Ma, and Peter Y. Wang, "The
   solvability of the negative Pell equation," Notes on Number Theory and
   Discrete Mathematics 24(3), 2018, 10-26.
   - URL: https://nntdm.net/volume-24-2018/number-3/10-26/
   - DOI: 10.7546/nntdm.2018.24.3.10-26
   - Supports: modern peer-reviewed context that solvability criteria are known
     through simple continued-fraction period length, and offers a separate
     construction/infinite-descent approach.
   - Use boundary: cite as context and reference trail unless ROOT performs a
     dedicated reading pass of its construction.

4. H. W. Lenstra Jr., "Solving the Pell Equation," Notices of the American
   Mathematical Society 49, 2002, 182-192.
   - URL: https://scholarlypublications.universiteitleiden.nl/handle/1887/2725756
   - Supports: general Pell background and historical/computational framing.
   - Use boundary: do not use as the exact negative-period theorem citation
     unless ROOT checks the relevant passage directly.

## Source Debt Remaining

- A textbook or peer-reviewed proof of the exact negative-Pell parity theorem
  in ROOT's period convention.
- A fully cited complete-quotient proof of the reverse direction:
  negative Pell solution implies odd period.
- A convention note for translating sources that count the block before the
  closing `2a0` term.
