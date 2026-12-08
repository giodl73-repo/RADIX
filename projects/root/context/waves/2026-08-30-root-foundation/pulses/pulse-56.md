# Pulse 56: Continued Fraction Derivations

Status: complete

## Aim

Derive the continued fractions for `sqrt(3)` and `sqrt(5)` directly from exact
remainder cycles.

## Changes

- Add ROOT-41 plan, draft, findings, sources, figure plan, and role review.
- Add a remainder-cycle derivation SVG.
- Update program, product plan, wave, and corpus navigation.

## Validation Targets

- Parse the SVG as XML.
- Confirm labels `continued fraction derivations`, `sqrt(3)`, `sqrt(5)`,
  `remainder cycle`, `[1; overline(1, 2)]`, and `[2; overline(4)]`.
- Confirm no root decimal approximations appear.
- Run `git diff --check`.

## Outcome

ROOT now derives the comparative continued-fraction examples for `sqrt(3)` and
`sqrt(5)`, strengthening the approximation branch without claiming the general
periodicity theorem.
