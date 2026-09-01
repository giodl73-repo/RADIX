# ROOT-29 Sources

Status: proof ledger

## Claim Ledger

| Claim | Type | Source posture | Status |
|---|---|---|---|
| Euclidean division in `Z[i]` gives `alpha = q beta + r` with `N(r) < N(beta)`. | theorem | ROOT-28. | Internal dependency. |
| Strict norm descent makes the algorithm terminate. | proof step | Nonnegative integer descent. | Proved in draft. |
| The last nonzero remainder is a gcd up to a unit. | theorem | Euclidean algorithm proof. | Proved in draft. |
| Back-substitution gives Bezout coefficients. | theorem | Standard Euclidean algorithm argument. | Proved in draft. |
| GCD/Bezout machinery implies unique factorization. | downstream theorem | Algebra source target or later proof packet. | Not proved here. |

## Internal Links

- `research/root-atlas/publications/root-27-gaussian-integer-proof-roadmap/`
- `research/root-atlas/publications/root-28-gaussian-euclidean-division/`

## Publication Debt

- Decide whether ROOT-30 proves the Euclidean-domain-to-UFD chain.
- Keep Fermat's two-square theorem unpromoted until UFD and modular steps are
  closed.
- Add external algebra references before public distribution.
