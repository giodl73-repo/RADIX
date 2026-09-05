# ROOT-66 Sources

Status: source-gate audit ledger

## Directly Checked

1. Wieb Bosma and Cor Kraaikamp, with student contributors, "Continued
   Fractions," Nijmegen course notes, 2012-2013.
   - URL: https://www.math.ru.nl/~bosma/Students/CF.pdf
   - Source class: university course notes.
   - Checked support: Chapter 5 states that Pell and negative-Pell solutions
     occur among convergents of `sqrt(d)`, gives the square-root period form,
     and states that if the smallest period `m` divides `n + 1`, then the
     convergent solves `x^2 - d y^2 = (-1)^(n+1)`.
   - Gate result: strong independent check for ROOT-65, but not a stable
     textbook edition.

2. Eric W. Weisstein, "Pell Equation," MathWorld.
   - URL: https://mathworld.wolfram.com/PellEquation.html
   - Source class: online mathematical reference.
   - Checked support: complete-quotient recurrence notation and norm identity
     formulas used as checkpoints in ROOT-64.
   - Gate result: useful formula support; not the final textbook-source check.

3. Bruce Ikenaga, "The Fermat-Pell Equation," Millersville University.
   - URL: https://sites.millersville.edu/bikenaga/number-theory/fermat-pell-equation/fermat-pell-equation.html
   - Source class: university lecture notes.
   - Checked support: full-block period notation and negative-Pell parity
     statement.
   - Gate result: supports convention and theorem orientation; not final
     textbook authority.

4. "On negative Pell equations: Solvability and unsolvability in integers,"
   Notes on Number Theory and Discrete Mathematics 24(3), 2018, 10-26.
   - URL: https://nntdm.net/volume-24-2018/number-3/10-26/
   - DOI: 10.7546/nntdm.2018.24.3.10-26
   - Source class: peer-reviewed article.
   - Checked support: abstract states that negative Pell solvability criteria
     via simple continued-fraction period length were previously established;
     references include Niven/Zuckerman/Montgomery and related negative-Pell
     literature.
   - Gate result: strong context; not a direct complete-quotient textbook
     proof passage.

## Bibliographic or Preview-Only

1. Carl Douglas Olds, "Continued Fractions," New Mathematical Library, vol. 9,
   Random House, 1963.
   - URL: https://books.google.com/books/about/Continued_Fractions.html?id=kpTrBIz1cMcC
   - Source class: textbook bibliographic target.
   - Checked support: Google Books metadata and snippet terms for continued
     fractions, complete quotient, Pell's equation, and relevant theorem
     vocabulary.
   - Gate result: not directly checked for theorem text. Do not use as final
     proof support yet.

2. Ivan Niven, Herbert S. Zuckerman, and Hugh L. Montgomery, "An Introduction
   to the Theory of Numbers," fifth edition, John Wiley & Sons, 1991.
   - Source class: textbook bibliographic target.
   - Checked support: cited by Chiang et al.; course listings point to sections
     on periodic continued fractions and Pell's equation.
   - Gate result: not directly checked for theorem text. Do not use as final
     proof support yet.

## Gate Decision

ROOT-66 preserves the public-release gate. ROOT-65 remains a private
publication-facing draft because no stable textbook theorem passage was
directly checked in this pulse.
