# ROOT-31 Sources

Status: source ledger

## Claim Ledger

| Claim | Type | Source posture | Status |
|---|---|---|---|
| Wilson's theorem: `(p - 1)! == -1 mod p` for prime `p`. | theorem | Standard number theory source target. | Cited/proof-needed. |
| Upper-half factorial terms are negatives of lower-half terms modulo `p`. | calculation | Self-contained modular arithmetic. | Proved in draft. |
| If `p == 1 mod 4`, then `(p - 1) / 2` is even. | calculation | Direct congruence arithmetic. | Proved in draft. |
| `((p - 1) / 2)!^2 == -1 mod p` for primes `p == 1 mod 4`. | conditional lemma | Wilson plus self-contained sign count. | Draft-proved conditional on Wilson. |
| Fermat's two-square theorem follows after Gaussian assembly. | downstream theorem | ROOT-30 plus ROOT-31 plus final argument. | Not proved here. |

## Internal Links

- `research/root-atlas/publications/root-27-gaussian-integer-proof-roadmap/`
- `research/root-atlas/publications/root-30-gaussian-unique-factorization/`

## Publication Debt

- Cite or prove Wilson's theorem.
- Use ROOT-30 and ROOT-31 together in a final assembly packet.
- Return to ROOT-23 only after the final theorem chain is written clearly.
