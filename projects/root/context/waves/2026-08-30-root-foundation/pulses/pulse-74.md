# Pulse 74: Convergent Gate

Status: complete

## Aim

Close the convergent gate in the negative Pell least-unit reverse route.

## Changes

- Add ROOT-59 plan, draft, findings, sources, figure plan, and role review.
- Add a convergent-gate SVG.
- Add `docs/research/negative-pell-convergent-gate.md`.
- Update program, product plan, wave, and corpus navigation.

## Validation Targets

- Parse the SVG as XML.
- Confirm labels `negative Pell solution`, `reduced fraction`,
  `Legendre threshold`, `convergent gate closed`, `sqrt(D) convergent`, and
  `endpoint gate remains`.
- Run `python scripts/negative-pell-table.py --check`.
- Confirm no root decimal approximations appear.
- Run `git diff --check`.

## Outcome

ROOT now proves that positive negative Pell solutions are continued-fraction
convergents of `sqrt(D)`. Endpoint placement remains open.
