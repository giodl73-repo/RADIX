# ROOT-44 Plan: Pell Norm Comparison

Status: draft-started
Claim stage: comparative norm-equation draft

## Key Question

How do the continued-fraction convergents for `sqrt(2)`, `sqrt(3)`, and
`sqrt(5)` compare when ROOT reads them as norm equations?

## Working Claim

For each nonsquare positive integer `D`, the quadratic-field norm is:

```text
N(x + y sqrt(D)) = x^2 - D y^2
```

The small convergents from ROOT-40 and ROOT-41 produce small norm values, but
the values are not identical across `D`.

## Method

1. Reuse the convergent rows from ROOT-40 and ROOT-41.
2. Compute `x^2 - D y^2` for each row.
3. Compare the norm patterns for `D = 2`, `D = 3`, and `D = 5`.
4. Keep the claim at comparison level, not a full Pell-solution theorem.
5. Record source debt for general Pell theory.

## Deliverable

A draft comparison, findings file, source ledger, role review, figure plan, and
SVG showing the norm table.

## Role Gates

- Mathematical Custodian: verify norm computations.
- Source Steward: keep Pell theory references as publication debt.
- Visual Editor: make the comparison table readable.
- Boundary Keeper: prevent recurrence and norm signs from becoming symbolism.

## Cross-Paper Interfaces

- Extends ROOT-37's norm formula.
- Compares ROOT-38 through ROOT-41 continued-fraction rows.
- Keeps ROOT-39's `D = 2` Pell generator from being overgeneralized.
