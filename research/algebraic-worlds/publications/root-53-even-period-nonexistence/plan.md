# ROOT-53 Plan: Even Period Nonexistence

Status: draft-started
Claim stage: theorem-direction scaffold

## Key Question

Why does even continued-fraction period length block the negative Pell branch?

## Working Claim

For nonsquare positive integer `D`, the even-period direction of the negative
Pell theorem says:

```text
period length L even -> x^2 - D y^2 = -1 has no integer solution
```

ROOT-53 records this as the nonexistence half of the parity theorem while
keeping the full complete-quotient proof source-gated.

## Method

1. State the even-period nonexistence direction.
2. Separate endpoint norm `1` from global nonexistence of norm `-1`.
3. Record the contrapositive form: negative Pell solution implies odd period.
4. Check sample even-period rows from ROOT-49.
5. Keep the theorem proof and standard references gated.

## Deliverable

A draft scaffold, findings file, source ledger, role review, figure plan, and
SVG showing even period as a no-`-1` branch gate.

## Role Gates

- Mathematical Custodian: verify logical direction and sample rows.
- Source Steward: gate full proof and references.
- Visual Editor: keep endpoint norm and global nonexistence separate.
- Boundary Keeper: prevent absence from becoming symbolic interpretation.

## Cross-Paper Interfaces

- Completes the direction named as missing in ROOT-52.
- Supports ROOT-48's period-parity theorem scaffold.
- Explains ROOT-49's even-period blocked rows.
