# Pulse 65: Negative Pell Table Script

Status: complete

## Aim

Make the ROOT-49 negative Pell `D = 2..30` table reproducible with a checked
script.

## Changes

- Add `scripts/negative-pell-table.py`.
- Add ROOT-50 plan, draft, findings, sources, figure plan, and role review.
- Add a reproducible table SVG.
- Update program, product plan, wave, and corpus navigation.

## Validation Targets

- Run `python scripts/negative-pell-table.py --check`.
- Parse the SVG as XML.
- Confirm labels `reproducible table`, `script`, `generated rows`,
  `ROOT-49 table`, `check passed`, and `not theorem proof`.
- Confirm no root decimal approximations appear.
- Run `git diff --check`.

## Outcome

ROOT now has a reproducible computation artifact for the negative Pell sample
table while preserving the distinction between sample evidence and proof.
