# ROOT-48 Plan: Negative Pell Period Parity

Status: draft-started
Claim stage: theorem scaffold

## Key Question

How does the period length of the continued fraction for `sqrt(D)` decide
whether:

```text
x^2 - D y^2 = -1
```

has an integer solution?

## Working Claim

For nonsquare positive integer `D`, the negative Pell equation is solvable
exactly when the continued-fraction period of `sqrt(D)` has odd length. ROOT-48
records this as a theorem scaffold and defers publication-grade proof and
standard citations.

## Method

1. Define period length `L` from the periodic continued fraction of `sqrt(D)`.
2. State the parity criterion.
3. Show sample rows for `D = 2`, `D = 3`, `D = 5`, `D = 7`, and `D = 13`.
4. Explain the bridge through convergent norms.
5. Gate the full proof and external references.

## Deliverable

A draft scaffold, findings file, source ledger, role review, figure plan, and
SVG showing odd period, even period, and the negative Pell branch.

## Role Gates

- Mathematical Custodian: verify sample period lengths and norm rows.
- Source Steward: hold theorem status at scaffold until references are added.
- Visual Editor: make odd/even branch split readable.
- Boundary Keeper: prevent parity from becoming numerological symbolism.

## Cross-Paper Interfaces

- Uses ROOT-38 through ROOT-41 for concrete continued fractions.
- Uses ROOT-43 for square-root periodicity.
- Uses ROOT-47 for the negative Pell obstruction need.
