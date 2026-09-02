# Pulse 52: Quadratic Fields

Status: complete

## Aim

Open the positive algebraic home of square roots by defining quadratic fields,
conjugation, and norm.

## Changes

- Add ROOT-37 plan, draft, findings, sources, figure plan, and role review.
- Add a quadratic-field SVG.
- Update program, product plan, wave, and corpus navigation.

## Validation Targets

- Parse the SVG as XML.
- Confirm labels `quadratic field`, `a + b sqrt(d)`, `conjugate`, `norm`,
  `Q(i)`, and `two-coordinate world`.
- Confirm no root decimal approximations appear.
- Run `git diff --check`.

## Outcome

ROOT now has a positive algebraic structure for square roots: adjoining
`sqrt(d)` creates a two-coordinate field with conjugation and norm.
