# Pulse 64: Negative Pell D Table

Status: complete

## Aim

Turn the negative Pell period-parity scaffold into a checked small-`D` sample
table.

## Changes

- Add ROOT-49 plan, draft, findings, sources, figure plan, and role review.
- Add a negative Pell `D = 2..30` table SVG.
- Update program, product plan, wave, and corpus navigation.

## Validation Targets

- Parse the SVG as XML.
- Confirm labels `verified D table`, `D = 2..30`, `odd period`,
  `even period`, `seed exists`, and `blocked by parity`.
- Confirm all live-row witnesses compute to `-1`.
- Confirm computed period lengths match the table.
- Confirm no root decimal approximations appear.
- Run `git diff --check`.

## Outcome

ROOT now has a verified sample ledger showing how period parity controls
negative Pell status for nonsquare `D = 2..30`.
