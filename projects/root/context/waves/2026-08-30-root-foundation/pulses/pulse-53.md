# Pulse 53: Continued Fractions for sqrt(2)

Status: complete

## Aim

Add the first rational-approximation packet by deriving the repeating continued
fraction for `sqrt(2)` and its convergent ladder.

## Changes

- Add ROOT-38 plan, draft, findings, sources, figure plan, and role review.
- Add a continued-fraction SVG.
- Update program, product plan, wave, and corpus navigation.

## Validation Targets

- Parse the SVG as XML.
- Confirm labels `continued fraction`, `sqrt(2)`, `[1; 2, 2, 2, ...]`,
  `convergents`, `Pell link`, and `no decimals`.
- Confirm no root decimal approximations appear.
- Run `git diff --check`.

## Outcome

ROOT now has a disciplined rational-approximation surface for exact roots:
`sqrt(2)` gives a repeating continued fraction and Pell-linked convergents.
