# Pulse 59: Pell Norm Comparison

Status: complete

## Aim

Compare `D = 2`, `D = 3`, and `D = 5` through the norm form
`x^2 - D y^2`.

## Changes

- Add ROOT-44 plan, draft, findings, sources, figure plan, and role review.
- Add a Pell norm comparison SVG.
- Update program, product plan, wave, and corpus navigation.

## Validation Targets

- Parse the SVG as XML.
- Confirm labels `Pell norm comparison`, `D = 2`, `D = 3`, `D = 5`,
  `x^2 - D y^2`, and `case-specific signs`.
- Confirm no root decimal approximations appear.
- Run `git diff --check`.

## Outcome

ROOT now compares continued-fraction convergents through a shared norm formula
while preserving the case-specific behavior of each root.
