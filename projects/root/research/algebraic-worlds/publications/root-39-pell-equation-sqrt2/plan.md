# ROOT-39 Plan: Pell Equation for sqrt(2)

Status: draft-started
Claim stage: norm-equation draft

## Key Question

How do the continued-fraction convergents for `sqrt(2)` become solutions to a
norm equation?

## Working Claim

In `Q(sqrt(2))`, the norm of `x + y sqrt(2)` is:

```text
N(x + y sqrt(2)) = x^2 - 2y^2
```

The powers of `1 + sqrt(2)` generate integer pairs `(x, y)` whose norms
alternate between `-1` and `1`. These pairs are exactly the structured
near-squares visible in ROOT-38's convergents.

## Method

1. Reuse ROOT-37's norm formula for `Q(sqrt(2))`.
2. Compute the first powers of `1 + sqrt(2)`.
3. Show how the coefficients give pairs `(x, y)`.
4. Verify `x^2 - 2y^2 = +/-1` for the first rows.
5. Keep the full theory of Pell equations and units as publication source
   debt.

## Deliverable

A draft essay, findings file, source ledger, role review, figure plan, and SVG
showing powers of `1 + sqrt(2)` as a Pell-solution generator.

## Role Gates

- Mathematical Custodian: verify norm calculations and recurrence.
- Source Steward: keep Pell and unit-theory references as publication debt.
- Visual Editor: make the coefficient ladder readable.
- Boundary Keeper: prevent recurrence from becoming symbolic interpretation.

## Cross-Paper Interfaces

- Depends on ROOT-37's quadratic-field norm.
- Extends ROOT-38's continued-fraction convergents.
- Prepares later real-quadratic field and unit-group work.
