# ROOT-45 Plan: Generalized Pell Scaffold

Status: draft-started
Claim stage: equation-family scaffold

## Key Question

How should ROOT classify Pell-style norm equations without overgeneralizing
from the `sqrt(2)` case?

## Working Claim

For nonsquare positive integer `D`, equations of the form:

```text
x^2 - D y^2 = N
```

are norm equations in `Q(sqrt(D))`. The cases `N = 1`, `N = -1`, and general
integer `N` should be treated separately.

## Method

1. Define the shared norm form.
2. Separate classical Pell, negative Pell, and generalized Pell equations.
3. Record what ROOT knows from `D = 2`, `D = 3`, and `D = 5`.
4. Identify solution-generation and existence questions as source debt.
5. Preserve the boundary between arithmetic classification and interpretation.

## Deliverable

A draft scaffold, findings file, source ledger, role review, figure plan, and
SVG showing the Pell-style equation family.

## Role Gates

- Mathematical Custodian: verify taxonomy and norm framing.
- Source Steward: keep existence and generation theorems source-gated.
- Visual Editor: make the equation-family split visible.
- Boundary Keeper: block symbolic readings of signs or solvability.

## Cross-Paper Interfaces

- Generalizes ROOT-39's `D = 2` Pell packet.
- Clarifies ROOT-44's case-specific norm comparison.
- Prepares later work on real quadratic units and classifying solutions.
