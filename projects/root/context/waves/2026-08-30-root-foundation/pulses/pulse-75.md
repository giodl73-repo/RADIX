# Pulse 75: Q-Return Gate

Status: complete

## Aim

Reduce negative Pell endpoint placement to a single complete-quotient
return-divisibility lemma.

## Changes

- Add ROOT-60 plan, draft, findings, sources, figure plan, and role review.
- Add a Q-return gate SVG.
- Add `docs/research/negative-pell-q-return-gate.md`.
- Update program, product plan, wave, and corpus navigation.

## Validation Targets

- Parse the SVG as XML.
- Confirm labels `negative-norm convergent`, `Q_(n+1) = 1`, `n + 1 odd`,
  `return divisibility`, `L divides n + 1`, and `L odd`.
- Run `python scripts/negative-pell-table.py --check`.
- Confirm no root decimal approximations appear.
- Run `git diff --check`.

## Outcome

ROOT now knows the remaining endpoint-placement gate precisely: prove that
`Q_k = 1` occurs only at period-return indices.
