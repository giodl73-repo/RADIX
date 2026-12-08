# ROOT-28 Sources

Status: proof ledger

## Claim Ledger

| Claim | Type | Source posture | Status |
|---|---|---|---|
| Every complex number is within coordinate distance `1/2` of a Gaussian integer. | elementary geometry | Self-contained nearest-integer argument. | Proved in draft. |
| `N(z - q) <= 1/2` under nearest Gaussian integer rounding. | calculation | Self-contained. | Proved in draft. |
| `N(r) = N(beta)N(z - q)`. | norm calculation | ROOT-27 norm identity; self-contained algebra. | Used in proof. |
| Gaussian integers admit Euclidean division by norm. | theorem | Internal proof in ROOT-28. | Draft-proved. |
| Euclidean division implies full unique factorization machinery. | downstream theorem | Standard algebra source target. | Not proved here. |

## Internal Links

- `research/root-atlas/publications/root-27-gaussian-integer-proof-roadmap/`

## Publication Debt

- Add a formal source for Gaussian integers as Euclidean domains.
- Decide whether ROOT proves the Euclidean-domain-to-UFD chain in ROOT-29.
- Keep Fermat's two-square theorem unpromoted until the modular and
  factorization steps are written or cited.
