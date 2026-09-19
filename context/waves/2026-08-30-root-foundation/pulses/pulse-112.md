# Pulse 112: Q(sqrt(3)) Units and Norm Orbits

Date: 2026-09-19
Status: complete for private internal theorem packet

## Intent

Test which ROOT-92–94 mechanisms survive in a contrasting real
quadratic field whose full and visible integer rings coincide and
whose norm-minus-one branch is obstructed.

## Result

- Added ROOT-95 plan, direct source custody, self-contained unit and
  fixed-norm orbit proofs, exact checker, argument/derivation traces,
  findings, and simulated role review.
- Proved all units are `±(2+sqrt(3))^n` and every nonzero norm orbit
  has one finitely searchable representative.
- Checked zero, empty norm -1 and 2, and two-orbit norm 13 cases.
  Kept ROOT private and TRACKER's pointer unchanged.

## Validation

- `python scripts/check-q3-unit-norm-orbits.py`.
- ROOT-87/88/89/90/92/93/94 exact checkers and `git diff --check`.
