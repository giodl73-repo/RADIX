# Pulse 63: Negative Pell Period Parity

Status: complete

## Aim

Add the continued-fraction parity scaffold that decides negative Pell branch
existence.

## Changes

- Add ROOT-48 plan, draft, findings, sources, figure plan, and role review.
- Add a negative Pell period-parity SVG.
- Update program, product plan, wave, and corpus navigation.

## Validation Targets

- Parse the SVG as XML.
- Confirm labels `period parity`, `sqrt(D)`, `L odd`, `L even`,
  `negative Pell seed`, and `no -1 branch`.
- Confirm sample witnesses for `D = 2`, `D = 5`, and `D = 13` compute to `-1`.
- Confirm no root decimal approximations appear.
- Confirm theorem status remains source-gated.
- Run `git diff --check`.

## Outcome

ROOT now has the global switch for negative Pell: odd square-root period length
means the `N = -1` branch has a seed, while even period length blocks it.
