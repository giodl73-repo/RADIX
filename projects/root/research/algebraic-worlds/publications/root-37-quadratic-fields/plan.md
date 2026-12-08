# ROOT-37 Plan: Quadratic Fields

Status: draft-started
Claim stage: algebraic-structure draft

## Key Question

What algebraic world is created when ROOT adjoins a square root to the rational
numbers?

## Working Claim

For squarefree rational `d`, adjoining `sqrt(d)` creates a quadratic field:

```text
Q(sqrt(d)) = {a + b sqrt(d) : a, b in Q}
```

This field has a conjugation operation and a norm:

```text
a + b sqrt(d) -> a - b sqrt(d)
N(a + b sqrt(d)) = a^2 - d b^2
```

These structures explain why square roots are not just lengths, but stable
two-dimensional algebraic systems.

## Method

1. Define the field form `a + b sqrt(d)`.
2. Show closure under addition, multiplication, and division by nonzero
   elements.
3. Introduce conjugation as the root-switching operation.
4. Introduce the norm as product with the conjugate.
5. Connect positive `d` to geometric roots and `d = -1` to Gaussian integers.

## Deliverable

A draft essay, findings file, source ledger, role review, figure plan, and SVG
showing the quadratic-field two-coordinate structure.

## Role Gates

- Mathematical Custodian: verify field closure, conjugation, and norm formulas.
- Source Steward: mark algebraic-number references as publication debt.
- Visual Editor: make the two-coordinate structure readable.
- Boundary Keeper: keep algebraic structure separate from symbolic hierarchy.

## Cross-Paper Interfaces

- Generalizes ROOT-01 through ROOT-05 square-root examples.
- Connects to ROOT-27 through ROOT-32 via `Q(i)` and Gaussian norms.
- Prepares continued fractions, Pell equations, and complex roots.
