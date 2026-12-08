# ROOT-32 Figure Plan

## Figure 1: Two-Square Assembly

Path:
`research/root-atlas/publications/root-32-two-square-theorem-assembly/figures/two-square-assembly.svg`

Purpose:

- show `x^2 == -1 mod p`;
- show `p | (x + i)(x - i)`;
- show `p` does not divide either factor;
- show `p = (a + bi)(a - bi)`;
- show `p = a^2 + b^2`.

Constraints:

- no decimal approximations;
- no symbolic or mystical language;
- keep Wilson citation/proof debt visible.

Validation:

- parse SVG as XML;
- confirm labels `x^2 == -1 mod p`, `p | (x + i)(x - i)`,
  `p = (a + bi)(a - bi)`, `p = a^2 + b^2`, and `Wilson debt`;
- confirm no root decimal approximations appear.
