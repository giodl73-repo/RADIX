# Pulse 76: Q-Return Divisibility

Status: complete

## Aim

Prove the `Q_k = 1 -> L divides k` return-divisibility gate under the reduced
complete-quotient invariant.

## Changes

- Add ROOT-61 plan, draft, findings, sources, figure plan, and role review.
- Add a Q-return divisibility SVG.
- Add `docs/research/negative-pell-q-return-divisibility.md`.
- Update program, product plan, wave, and corpus navigation.

## Validation Targets

- Parse the SVG as XML.
- Confirm labels `reduced invariant`, `Q_k = 1`, `P_k = a0`, `return state`,
  `L divides k`, and `reverse direction conditional`.
- Run `python scripts/negative-pell-table.py --check`.
- Confirm no root decimal approximations appear.
- Run `git diff --check`.

## Outcome

ROOT now closes the Q-return divisibility gate conditionally and identifies
complete-quotient source custody as the remaining publication gate.
