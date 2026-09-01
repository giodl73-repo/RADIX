# ROOT-33 Plan: Wilson Theorem Proof

Status: draft-started
Claim stage: internal theorem proof

## Key Question

Can ROOT close the Wilson dependency left open by ROOT-31 and ROOT-32?

## Working Claim

For prime `p`:

```text
(p - 1)! == -1 mod p
```

This follows by pairing every nonzero residue modulo `p` with its
multiplicative inverse. Only `1` and `p - 1` are self-inverse.

## Method

1. Work in the nonzero residue classes modulo prime `p`.
2. Use the fact that every nonzero residue has a multiplicative inverse.
3. Show self-inverse residues satisfy `x^2 == 1 mod p`.
4. Factor `x^2 - 1 = (x - 1)(x + 1)`.
5. Since `p` is prime, conclude `x == 1` or `x == -1 mod p`.
6. Pair all other residues with their inverses; each pair multiplies to `1`.
7. The total product is therefore `1 * (-1) == -1 mod p`.

## Deliverable

A proof draft, findings file, source ledger, role review, figure plan, and one
SVG showing inverse pairing among nonzero residues.

## Role Gates

- Mathematical Custodian: verify inverse existence and self-inverse argument.
- Source Steward: keep external citation debt visible for publication.
- Visual Editor: make inverse-pair cancellation readable.
- Boundary Keeper: no symbolic reading of `1` and `-1`.

## Cross-Paper Interfaces

- Closes Wilson proof debt for ROOT-31.
- Removes the conditional Wilson blocker from ROOT-32's internal chain.
- Does not by itself make the public packet citation-complete.
