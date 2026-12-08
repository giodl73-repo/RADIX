# ROOT-33 Sources

Status: proof ledger

## Claim Ledger

| Claim | Type | Source posture | Status |
|---|---|---|---|
| Every nonzero residue modulo prime `p` has an inverse. | theorem | Elementary modular arithmetic; follows from Bezout over integers. | Used in draft proof. |
| Only `1` and `-1` are self-inverse modulo prime `p`. | theorem | Self-contained factor argument. | Proved in draft. |
| Non-self-inverse residues pair with distinct inverses. | proof step | Direct inverse pairing. | Proved in draft. |
| `(p - 1)! == -1 mod p`. | theorem | Internal proof in ROOT-33. | Draft-proved. |

## Internal Links

- `research/root-atlas/publications/root-31-modular-square-root-minus-one/`
- `research/root-atlas/publications/root-32-two-square-theorem-assembly/`

## Publication Debt

- Add an external number theory citation for Wilson's theorem.
- Decide whether to expand inverse-existence proof with integer Bezout.
- Update ROOT-31 and ROOT-32 language so Wilson is internal draft support, not
  unwritten proof debt.
