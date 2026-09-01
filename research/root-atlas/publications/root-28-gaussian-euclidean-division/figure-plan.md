# ROOT-28 Figure Plan

## Figure 1: Nearest Gaussian Integer

Path:
`research/root-atlas/publications/root-28-gaussian-euclidean-division/figures/nearest-gaussian-integer.svg`

Purpose:

- show a complex quotient `z = alpha / beta`;
- show the nearest Gaussian integer `q = m + ni`;
- show the rounding square with half-side `1/2`;
- label the bound `N(z - q) <= 1/2 < 1`.

Constraints:

- no decimal approximations;
- no symbolic or mystical language;
- no claim that Fermat's theorem is proved by this figure.

Validation:

- parse SVG as XML;
- confirm labels `z = alpha / beta`, `q = m + ni`, `1/2`, and
  `N(z - q) <= 1/2 < 1`;
- confirm no decimal approximations appear.
