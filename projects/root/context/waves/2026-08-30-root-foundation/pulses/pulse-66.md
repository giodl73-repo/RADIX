# Pulse 66: Convergent Norm Identity

Status: complete

## Aim

Add the proof-appendix scaffold connecting continued-fraction convergents to
Pell norm candidates.

## Changes

- Add ROOT-51 plan, draft, findings, sources, figure plan, and role review.
- Add a convergent norm SVG.
- Update program, product plan, wave, and corpus navigation.

## Validation Targets

- Parse the SVG as XML.
- Confirm labels `convergent norm`, `p_n / q_n`, `recurrence`,
  `determinant`, `p_n^2 - D q_n^2`, and `Pell candidate`.
- Confirm example norm rows compute correctly.
- Run `python scripts/negative-pell-table.py --check`.
- Confirm no root decimal approximations appear.
- Run `git diff --check`.

## Outcome

ROOT now has the recurrence-to-norm bridge needed before attempting the full
negative Pell period-parity proof.
