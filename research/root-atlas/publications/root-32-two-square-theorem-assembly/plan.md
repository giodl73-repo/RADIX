# ROOT-32 Plan: Two-Square Theorem Assembly

Status: draft-started
Claim stage: internal theorem assembly, publication citations still needed

## Key Question

Can ROOT assemble the `p == 1 mod 4` direction of Fermat's two-square theorem
from the Gaussian-integer proof chain?

## Working Claim

Using ROOT-30 and ROOT-31, ROOT can assemble the theorem:

```text
odd prime p == 1 mod 4 -> p = a^2 + b^2
```

This completes the hard direction needed by ROOT-23, conditional on Wilson's
theorem being cited or proved.

## Method

1. Use ROOT-31 to obtain `x^2 == -1 mod p`.
2. Rewrite as `p divides x^2 + 1`.
3. In `Z[i]`, factor `x^2 + 1 = (x + i)(x - i)`.
4. Show rational prime `p` divides the product but not either factor.
5. Use ROOT-30 UFD machinery: if `p` were Gaussian-prime, this would be
   impossible.
6. Conclude `p` is reducible in `Z[i]`.
7. Factor `p = alpha beta`, take norms, and obtain `p = a^2 + b^2`.

## Deliverable

A theorem-assembly draft, findings file, source ledger, figure plan, role
review, and one SVG showing the bridge from modular root to Gaussian factor.

## Role Gates

- Mathematical Custodian: verify the non-divisibility and norm-factor steps.
- Source Steward: keep Wilson citation/proof debt visible.
- Visual Editor: keep the proof chain legible.
- Boundary Keeper: no symbolic hierarchy between congruence classes.

## Cross-Paper Interfaces

- Depends on ROOT-30 for UFD machinery.
- Depends on ROOT-31 for the modular square root of `-1`.
- Upgrades ROOT-23's hard direction to internally assembled draft theorem.
