# Pulse 70: Negative Pell Source Notes

Status: complete

## Aim

Add external source custody for the negative Pell period-parity theorem and its
indexing conventions.

## Changes

- Add ROOT-55 plan, draft, findings, sources, figure plan, and role review.
- Add a negative-Pell source-custody SVG.
- Add `docs/research/negative-pell-theorem-source-notes.md`.
- Update program, product plan, wave, and corpus navigation.

## Validation Targets

- Parse the SVG as XML.
- Confirm labels `source custody`, `MathWorld`, `Ikenaga`, `Chiang 2018`,
  `Lenstra 2002`, and `indexing gate`.
- Run `python scripts/negative-pell-table.py --check`.
- Confirm no root decimal approximations appear.
- Run `git diff --check`.

## Outcome

ROOT now has source custody for the negative Pell parity theorem. The packet
records usable references, indexing translation, and remaining publication
proof gates without overstating theorem readiness.
