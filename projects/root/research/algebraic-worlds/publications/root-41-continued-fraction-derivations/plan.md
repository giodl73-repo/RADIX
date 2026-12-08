# ROOT-41 Plan: Continued Fraction Derivations

Status: draft-started
Claim stage: derivation draft

## Key Question

Can ROOT derive the continued fractions for `sqrt(3)` and `sqrt(5)` directly,
instead of only listing their patterns?

## Working Claim

The continued fractions:

```text
sqrt(3) = [1; overline(1, 2)]
sqrt(5) = [2; overline(4)]
```

come from finite remainder cycles. The cycle for `sqrt(3)` has two repeating
terms; the cycle for `sqrt(5)` has one repeating term after the initial
integer part.

## Method

1. Apply the continued-fraction remainder algorithm to `sqrt(3)`.
2. Show the two-step cycle for `sqrt(3)`.
3. Apply the same method to `sqrt(5)`.
4. Show the one-step cycle for `sqrt(5)`.
5. Record convergents as fractions only.

## Deliverable

A draft essay, findings file, source ledger, role review, figure plan, and SVG
showing the two remainder cycles.

## Role Gates

- Mathematical Custodian: verify the remainder transformations and convergents.
- Source Steward: keep general periodicity theorem references as source debt.
- Visual Editor: show both cycles without decimal approximations.
- Boundary Keeper: block symbolic reading of cycle length.

## Cross-Paper Interfaces

- Deepens ROOT-40's comparative continued-fraction table.
- Supports later Pell/norm comparison rows.
- Keeps the full periodicity theorem separate from example derivations.
