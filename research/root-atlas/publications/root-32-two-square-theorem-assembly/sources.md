# ROOT-32 Sources

Status: theorem assembly ledger

## Claim Ledger

| Claim | Type | Source posture | Status |
|---|---|---|---|
| `Z[i]` is a UFD. | theorem | ROOT-30. | Internal draft dependency. |
| For prime `p == 1 mod 4`, there is `x` with `x^2 == -1 mod p`. | conditional theorem | ROOT-31, conditional on Wilson. | Internal draft dependency; Wilson citation/proof needed. |
| `x^2 + 1 = (x + i)(x - i)`. | algebra | Direct identity. | Verified in draft. |
| Rational `p` divides neither `x + i` nor `x - i` in `Z[i]`. | divisibility claim | Coordinate divisibility. | Proved in draft. |
| Reducibility of `p` in `Z[i]` gives a factor of norm `p`. | norm argument | ROOT-30 plus integer norm factorization. | Proved in draft. |
| `p == 1 mod 4 -> p = a^2 + b^2`. | theorem assembly | ROOT-30 plus ROOT-31. | Draft-assembled. |

## Internal Links

- `research/root-atlas/publications/root-23-prime-rectangle-diagonals/`
- `research/root-atlas/publications/root-30-gaussian-unique-factorization/`
- `research/root-atlas/publications/root-31-modular-square-root-minus-one/`

## Publication Debt

- Cite or prove Wilson's theorem.
- Add external algebra citations for the Gaussian UFD chain, or expand
  ROOT-28 through ROOT-30 into publication-grade proof.
- Update ROOT-23 only after role review approves the theorem status wording.
