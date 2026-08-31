# Pulse 32: Oxygen-family measured trend

## Goal

Extend the oxygen-family molecular-orbital case from qualitative magnetic
prediction into a measured bond-length trend without overclaiming bond order as
a measurement formula.

## Changes

- Add ROOT-17 plan, findings, sources, draft, figure plan, and role review.
- Add an oxygen-family measured-trend SVG.
- Update the research program, corpus, product plan, and active wave.

## Validation

- Parse SVG as XML.
- Confirm species sequence `O2+`, `O2`, `O2-`, `O2^2-`.
- Confirm bond-order sequence `2.5`, `2`, `1.5`, `1`.
- Confirm length sequence `112.2`, `120.7`, `128`, `149`.
- Confirm measured claims are framed as trend evidence, not formula.
- `git diff --check`.

## Result

ROOT now has a measured-evidence bridge from molecular-orbital occupancy to
oxygen-family bond-length trend.
