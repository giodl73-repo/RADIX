# Pulse 33: Molecular measurement evidence cards

## Goal

Add a measured-data evidence-card protocol so oxygen-family values and later
molecular measurements are not promoted without species, context, source class,
and allowed-claim review.

## Changes

- Add ROOT-18 plan, findings, sources, draft, figure plan, and role review.
- Add a molecular measurement evidence-card template.
- Add oxygen-family starter evidence cards.
- Add a source-custody gate SVG.
- Update program, corpus, product plan, and active wave navigation.

## Validation

- Parse SVG as XML.
- Confirm evidence-card fields include species, charge, property, value, unit,
  state, method, source class, retrieval path, allowed claim, and publication
  status.
- Confirm ROOT-17 ion values remain draft-only until technical source pass.
- `git diff --check`.

## Result

ROOT now has a protocol for moving molecular measurements from teaching trend
to publication evidence.
