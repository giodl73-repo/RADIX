# Pulse 55: Comparative Continued Fractions

Status: complete

## Aim

Compare continued fractions for `sqrt(2)`, `sqrt(3)`, and `sqrt(5)` without
using decimal approximations.

## Changes

- Add ROOT-40 plan, draft, findings, sources, figure plan, and role review.
- Add a comparative continued-fraction SVG.
- Update program, product plan, wave, and corpus navigation.

## Validation Targets

- Parse the SVG as XML.
- Confirm labels `comparative continued fractions`, `sqrt(2)`, `sqrt(3)`,
  `sqrt(5)`, `period length`, and `no decimals`.
- Confirm no root decimal approximations appear.
- Run `git diff --check`.

## Outcome

ROOT now has a comparative approximation atlas showing that square-root
continued fractions repeat, but with different periods and first terms.
