# ROOT-47 Plan: Negative Pell Obstructions

Status: draft-started
Claim stage: obstruction scaffold

## Key Question

When does the negative Pell branch:

```text
x^2 - D y^2 = -1
```

fail before any unit ladder can begin?

## Working Claim

The negative Pell equation is not automatically solvable. Some failures can be
seen by modular obstruction, and the broader criterion is connected to the
period length of the continued fraction for `sqrt(D)`.

## Method

1. Define the negative Pell branch as a norm `-1` branch.
2. Separate a found solution from a generated ladder.
3. Show small modular obstructions for selected `D`.
4. Compare these rows with the continued-fraction parity theorem as source debt.
5. Keep full classification source-gated.

## Deliverable

A draft scaffold, findings file, source ledger, role review, figure plan, and
SVG showing the difference between a live `-1` branch and an obstructed branch.

## Role Gates

- Mathematical Custodian: verify modular obstruction examples.
- Source Steward: gate the continued-fraction parity theorem.
- Visual Editor: distinguish found branch from blocked branch.
- Boundary Keeper: prevent failure examples from becoming symbolic hierarchy.

## Cross-Paper Interfaces

- Depends on ROOT-43 for square-root continued-fraction periodicity.
- Depends on ROOT-45 for Pell branch vocabulary.
- Depends on ROOT-46 for unit ladders after a seed solution exists.
