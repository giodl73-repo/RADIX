# Pulse 111: Visible/Full Q(sqrt(5)) Orbit Crosswalk

Date: 2026-09-19
Status: complete for private internal theorem packet

## Intent

Resolve how ROOT-93's full-ring norm orbits meet the older visible
`Z[sqrt(5)]` Pell order; keep full and visible unit actions distinct.

## Result

- Added ROOT-94 plan, source ledger, exact parity/index proof, findings,
  simulated role review, argument and derivation traces, and checker.
- Proved the visible unit and norm-one subgroups, index-three relation,
  and one-versus-three visible-orbit split by norm parity.
- Checked zero, empty, odd, and multiple-of-four cases. Kept ROOT
  private and TRACKER's pointer unchanged.

## Validation

- `python scripts/check-q5-visible-full-orbits.py`.
- ROOT-87/88/89/90/92/93 exact checkers and `git diff --check`.
