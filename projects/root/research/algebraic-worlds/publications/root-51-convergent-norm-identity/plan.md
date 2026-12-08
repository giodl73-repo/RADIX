# ROOT-51 Plan: Convergent Norm Identity

Status: draft-started
Claim stage: proof-appendix scaffold

## Key Question

How do continued-fraction convergents produce the Pell norm expression:

```text
p_n^2 - D q_n^2
```

that ROOT uses in the negative Pell sequence?

## Working Claim

The convergent recurrences produce integer pairs `(p_n, q_n)`. The determinant
identity explains why consecutive convergents are tightly coupled, and the
quantity `p_n^2 - D q_n^2` is the norm of `p_n + q_n sqrt(D)`.

## Method

1. Define convergent recurrences.
2. State and prove the determinant identity by induction.
3. Translate each convergent into a quadratic-field element.
4. Compute the norm expression.
5. Keep period-endpoint sign classification source-gated.

## Deliverable

A draft appendix scaffold, findings file, source ledger, role review, figure
plan, and SVG showing the route from continued-fraction recurrence to Pell norm.

## Role Gates

- Mathematical Custodian: verify recurrence and determinant identity.
- Source Steward: keep period-endpoint classification and parity theorem gated.
- Visual Editor: show recurrence-to-norm bridge clearly.
- Boundary Keeper: prevent algebraic identity from becoming symbolic claim.

## Cross-Paper Interfaces

- Supports ROOT-48's period-parity theorem scaffold.
- Supports ROOT-49 and ROOT-50 table validation.
- Connects ROOT-43 complete quotients to ROOT-45 Pell branches.
