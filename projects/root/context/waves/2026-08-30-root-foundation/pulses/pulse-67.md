# Pulse 67: Period Endpoint Sign

Status: complete

## Aim

Add the one-period endpoint sign scaffold for square-root continued fractions.

## Changes

- Add ROOT-52 plan, draft, findings, sources, figure plan, and role review.
- Add a period endpoint sign SVG.
- Update program, product plan, wave, and corpus navigation.

## Validation Targets

- Parse the SVG as XML.
- Confirm labels `period endpoint`, `L`, `p_{L-1} / q_{L-1}`, `(-1)^L`,
  `odd gives -1`, and `seed direction`.
- Confirm odd-period endpoint examples compute to `-1`.
- Confirm selected even-period endpoint examples compute to `1`.
- Run `python scripts/negative-pell-table.py --check`.
- Confirm no root decimal approximations appear.
- Run `git diff --check`.

## Outcome

ROOT now has the seed-producing half of the negative Pell parity mechanism:
one-period endpoints have norm sign `(-1)^L`.
