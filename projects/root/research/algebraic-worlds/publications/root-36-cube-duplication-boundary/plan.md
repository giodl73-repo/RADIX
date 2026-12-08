# ROOT-36 Plan: Cube Duplication Boundary

Status: draft-started
Claim stage: theorem-boundary draft

## Key Question

Why does doubling a cube fall outside straightedge-compass construction even
though it asks for a simple-looking root?

## Working Claim

Doubling a unit cube requires constructing a length `x` such that:

```text
x^3 = 2
```

The length is `cuberoot(2)`. Its minimal polynomial over the rationals has
degree `3`, so it cannot live in a straightedge-compass tower built only from
degree-`1` and degree-`2` extensions.

## Method

1. Translate the geometric problem into the equation `x^3 = 2`.
2. Record why `t^3 - 2` is irreducible over the rationals.
3. Compare degree `3` against the quadratic tower rule from ROOT-35.
4. State the boundary without overclaiming about all cubic equations.
5. Keep source debt visible for publication.

## Deliverable

A draft essay, findings file, source ledger, role review, figure plan, and SVG
showing why `cuberoot(2)` does not fit the quadratic-tower constructibility
gate.

## Role Gates

- Mathematical Custodian: verify the degree and irreducibility argument.
- Source Steward: keep classical impossibility references as publication debt.
- Visual Editor: show the tower mismatch cleanly.
- Boundary Keeper: prevent impossibility from becoming symbolic hierarchy.

## Cross-Paper Interfaces

- Depends on ROOT-35's constructible-root boundary.
- Prepares angle trisection and algebraic-degree examples.
- Separates square-root constructibility from arbitrary radical expressions.
