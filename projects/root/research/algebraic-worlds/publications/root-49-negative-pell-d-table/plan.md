# ROOT-49 Plan: Negative Pell D Table

Status: draft-started
Claim stage: verified sample table

## Key Question

What does the negative Pell period-parity criterion look like across small
nonsquare values of `D`?

## Working Claim

For nonsquare `D = 2..30`, the computed continued-fraction period parity
matches the negative Pell status predicted in ROOT-48: odd period gives a
visible seed for `x^2 - D y^2 = -1`; even period gives no `-1` branch.

## Method

1. Exclude square values of `D`.
2. Compute the continued-fraction period block for `sqrt(D)`.
3. Record period length and parity.
4. Record the first detected negative Pell witness when parity is odd.
5. Keep the table as verified sample evidence, not a proof of the theorem.

## Deliverable

A draft table, findings file, source ledger, role review, figure plan, and SVG
showing the small-`D` split between odd-period live rows and even-period blocked
rows.

## Role Gates

- Mathematical Custodian: verify period lengths and witness equations.
- Source Steward: preserve theorem proof as source debt.
- Visual Editor: keep the table summary readable.
- Boundary Keeper: prevent small-sample patterns from becoming symbolic claims.

## Cross-Paper Interfaces

- Depends on ROOT-48 for the parity criterion.
- Extends ROOT-47's live and blocked examples.
- Prepares a future proof appendix or larger computational ledger.
