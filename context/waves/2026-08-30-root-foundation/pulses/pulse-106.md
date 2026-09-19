# Pulse 106: Unit Actions in the Full Integer Basis

Date: 2026-09-19
Status: complete for private proof packet

## Intent

Extend ROOT-87's visible-order unit action to ROOT-88's full half-integral
basis when squarefree `d=1 mod 4`.

## Result

- Added ROOT-89 plan, source ledger, proof, figure plan, findings, and
  simulated role review.
- Traced 18 logical claims and 20 derivation steps with no P1/P2/P3 fault.
- Checked 3,872 exact bounded unit/pair cases, plus `d=5` basis conjugacy
  and the finite-order `d=-3` contrast.
- Preserved ROOT privacy and left TRACKER pointer unchanged.

## Validation

- `python scripts/check-full-basis-unit-action.py`.
- `git diff --check`.
- No biological, symbolic, mystical, or medical claim.
