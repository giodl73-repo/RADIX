# Pulse 73: Least-Unit Reverse Route

Status: complete

## Aim

Define an internal least-unit route for proving that negative Pell solvability
forces odd continued-fraction period.

## Changes

- Add ROOT-58 plan, draft, findings, sources, figure plan, and role review.
- Add a least-unit reverse-route SVG.
- Add `docs/research/negative-pell-least-unit-reverse-route.md`.
- Update program, product plan, wave, and corpus navigation.

## Validation Targets

- Parse the SVG as XML.
- Confirm labels `least unit`, `approximation pressure`, `convergent gate`,
  `endpoint gate`, `norm sign`, and `odd period`.
- Run `python scripts/negative-pell-table.py --check`.
- Confirm no root decimal approximations appear.
- Run `git diff --check`.

## Outcome

ROOT now has a credible internal proof route for the negative Pell reverse
direction, with the convergent and endpoint-placement gates explicit.
