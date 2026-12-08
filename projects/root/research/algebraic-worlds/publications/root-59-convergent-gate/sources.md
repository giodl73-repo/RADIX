# ROOT-59 Sources

Status: source-backed proof note

## Checked Sources

1. Jaroslav Hancl and Tho Phuoc Nguyen, "On a Theorem of Legendre on
   Diophantine Approximation," arXiv:2407.11166v1, 2024.
   - URL: https://arxiv.org/abs/2407.11166
   - Supports: statement of Legendre's theorem that an irreducible fraction
     satisfying `|alpha - p/q| < 1/(2q^2)` is a convergent, with historical
     attribution to Legendre's 1830 text.
   - Use boundary: modern arXiv source for theorem statement and reference
     trail; not the final textbook citation.

2. Mathlib documentation,
   `Mathlib.NumberTheory.DiophantineApproximation.Basic`.
   - URL: https://leanprover-community.github.io/mathlib4_docs/Mathlib/NumberTheory/DiophantineApproximation/Basic.html
   - Supports: formalized statement of Legendre's theorem that the
     `1/(2q^2)` inequality forces a rational to be a convergent.
   - Use boundary: formalized support for the theorem statement; ROOT does not
     import or mechanically check Lean proof artifacts here.

3. Prior ROOT source trail for continued-fraction and Pell identities.
   - ROOT-56 and ROOT-58 carry Liberati et al., Gawron-Kobos, Ikenaga, and
     MathWorld as source context.
   - Use boundary: those sources support the broader theorem route, while
     ROOT-59 specifically uses Legendre's convergent criterion.

## Source Debt Remaining

- A preferred textbook citation for Legendre's theorem, such as Hardy-Wright or
  Khinchin, checked directly.
- A proof or source for endpoint placement of negative Pell convergents.
