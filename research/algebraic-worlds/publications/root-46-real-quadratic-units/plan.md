# ROOT-46 Plan: Real Quadratic Units

Status: draft-started
Claim stage: unit-generation scaffold

## Key Question

How do norm-`1` and norm-`-1` elements generate Pell-style solution ladders in
real quadratic fields?

## Working Claim

Inside the visible order `Z[sqrt(D)]`, an element:

```text
x + y sqrt(D)
```

with norm `1` or `-1` has an inverse of the same form. Such elements act as
units, and multiplying by a norm-`1` unit preserves the right-hand side of:

```text
x^2 - D y^2 = N
```

## Method

1. Define unit behavior through norm and inverse.
2. Show the norm-`1` preservation rule.
3. Compare small generators for `D = 2`, `D = 3`, and `D = 5`.
4. Keep full ring-of-integers and fundamental-unit theory source-gated.
5. Preserve the distinction between examples and classification.

## Deliverable

A draft scaffold, findings file, source ledger, role review, figure plan, and
SVG showing unit multiplication as solution-ladder motion.

## Role Gates

- Mathematical Custodian: verify norm and inverse claims in `Z[sqrt(D)]`.
- Source Steward: keep full unit theory and ring-of-integers nuance gated.
- Visual Editor: make unit action readable.
- Boundary Keeper: prevent unit generation from becoming symbolic hierarchy.

## Cross-Paper Interfaces

- Depends on ROOT-37's norm and conjugation language.
- Extends ROOT-39 and ROOT-45 through solution generation.
- Prepares fundamental units and negative Pell examples.
