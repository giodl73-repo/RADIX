# Pulse 77: Negative Pell Theorem Assembly

Status: complete

## Aim

Assemble the negative Pell period-parity theorem from the local proof packets
while keeping publication source custody visible.

## Changes

- Add ROOT-62 plan, draft, findings, sources, figure plan, and role review.
- Add a negative Pell theorem assembly SVG.
- Add `docs/research/negative-pell-theorem-assembly.md`.
- Update program, product plan, wave, and corpus navigation.

## Validation Targets

- Parse the SVG as XML.
- Confirm labels `theorem assembly`, `odd period seed`, `negative solution`,
  `convergent`, `Q-return`, and `source custody pending`.
- Run `python scripts/negative-pell-table.py --check`.
- Confirm no root decimal approximations appear.
- Run `git diff --check`.

## Outcome

ROOT now has the negative Pell period-parity theorem structurally assembled.
Final publication status still waits on complete-quotient source custody.
