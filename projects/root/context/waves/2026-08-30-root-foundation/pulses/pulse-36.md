# Pulse 36: Oxygen exact-field extraction

## Goal

Add the exact-field extraction gate that prevents oxygen-family measurement
rows from being upgraded before source fields, units, contexts, and allowed
claims are recorded.

## Changes

- Add ROOT-21 plan, findings, sources, draft, extraction worksheet, and role
  review.
- Update program, product plan, corpus, and active wave navigation.

## Validation

- Confirm worksheet states include `target named`, `field located`,
  `field copied to card`, `role-reviewed`, and `publication-ready`.
- Confirm no oxygen-family row starts as publication-ready.
- Confirm only `field copied to card` or later can upgrade claims.
- Confirm bond energy and magnetic susceptibility remain out of scope.
- `git diff --check`.

## Result

ROOT now has a formal extraction gate between source discovery and evidence-card
upgrade.
