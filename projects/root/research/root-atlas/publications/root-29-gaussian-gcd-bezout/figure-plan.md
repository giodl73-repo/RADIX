# ROOT-29 Figure Plan

## Figure 1: Gaussian Euclidean Algorithm

Path:
`research/root-atlas/publications/root-29-gaussian-gcd-bezout/figures/gaussian-gcd-bezout.svg`

Purpose:

- show repeated division with smaller remainders;
- show norm descent;
- show the last nonzero remainder as `g`;
- show back-substitution giving `g = x alpha + y beta`.

Constraints:

- no decimal approximations;
- no symbolic or mystical language;
- no claim that UFD or Fermat's theorem is already proved.

Validation:

- parse SVG as XML;
- confirm labels `alpha = q beta + r`, `N(r) < N(beta)`,
  `last nonzero remainder`, and `g = x alpha + y beta`;
- confirm no root decimal approximations appear.
