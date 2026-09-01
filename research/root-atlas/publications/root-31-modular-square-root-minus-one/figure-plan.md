# ROOT-31 Figure Plan

## Figure 1: Wilson Half-Factorial Pairing

Path:
`research/root-atlas/publications/root-31-modular-square-root-minus-one/figures/wilson-half-factorial-pairing.svg`

Purpose:

- show `(p - 1)!`;
- split it into lower and upper halves;
- show the upper half as negatives modulo `p`;
- label `x = ((p - 1) / 2)!`;
- label `x^2 == -1 mod p`.

Constraints:

- no decimal approximations;
- no symbolic or mystical language;
- no claim that Wilson's theorem is proved here;
- no claim that Fermat's theorem is fully assembled here.

Validation:

- parse SVG as XML;
- confirm labels `Wilson`, `x = ((p - 1) / 2)!`,
  `x^2 == -1 mod p`, and `p == 1 mod 4`;
- confirm no root decimal approximations appear.
