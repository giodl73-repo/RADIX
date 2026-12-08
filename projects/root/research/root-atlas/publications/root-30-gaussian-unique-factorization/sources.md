# ROOT-30 Sources

Status: proof ledger

## Claim Ledger

| Claim | Type | Source posture | Status |
|---|---|---|---|
| Euclidean division holds in `Z[i]`. | theorem | ROOT-28. | Internal dependency. |
| GCDs and Bezout identities hold in `Z[i]`. | theorem | ROOT-29. | Internal dependency. |
| Irreducible factorizations exist by norm descent. | theorem | Self-contained from the norm. | Proved in draft. |
| Bezout implies Euclid's lemma for irreducibles. | theorem | Self-contained from ROOT-29. | Proved in draft. |
| `Z[i]` is a UFD. | theorem | Internal proof chain; external algebra citation needed before publication. | Draft-proved. |
| Fermat's two-square theorem follows after modular input. | downstream theorem | Requires `sqrt(-1) mod p` lemma. | Not proved here. |

## Internal Links

- `research/root-atlas/publications/root-27-gaussian-integer-proof-roadmap/`
- `research/root-atlas/publications/root-28-gaussian-euclidean-division/`
- `research/root-atlas/publications/root-29-gaussian-gcd-bezout/`

## Publication Debt

- Add an external abstract algebra source for Euclidean domains and UFDs.
- Add or cite the modular lemma for primes `p == 1 mod 4`.
- Then return to ROOT-23 and decide whether to promote the two-square theorem
  from cited classification to internally supported theorem.
