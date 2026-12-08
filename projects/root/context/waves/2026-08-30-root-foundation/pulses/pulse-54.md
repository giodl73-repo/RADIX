# Pulse 54: Pell Equation for sqrt(2)

Status: complete

## Aim

Connect ROOT-38's continued-fraction convergents to ROOT-37's quadratic-field
norm by treating `x^2 - 2y^2 = +/-1` as a Pell equation.

## Changes

- Add ROOT-39 plan, draft, findings, sources, figure plan, and role review.
- Add a Pell-equation SVG for `sqrt(2)`.
- Update program, product plan, wave, and corpus navigation.

## Validation Targets

- Parse the SVG as XML.
- Confirm labels `Pell equation`, `Q(sqrt(2))`, `1 + sqrt(2)`,
  `x^2 - 2y^2`, `convergents`, and `norm +/-1`.
- Confirm no root decimal approximations appear.
- Run `git diff --check`.

## Outcome

ROOT now connects exact root, rational approximation, and norm equation through
the same quadratic-field structure.
