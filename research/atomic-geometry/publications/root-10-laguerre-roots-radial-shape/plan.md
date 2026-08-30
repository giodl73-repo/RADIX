# Plan: Laguerre Roots and Radial Shape

**Module:** atomic-geometry
**Track:** Quantum Form
**Position:** ROOT-10
**Venue:** ROOT essay series / quantum-geometry explainer
**Depends on:** ROOT-08, ROOT-09

---

## Problem

ROOT-09 counted radial nodes. ROOT-10 asks where those nodes come from. The
answer lives in the radial function's polynomial factor, but a first draft must
avoid drowning the reader in special-function notation.

## Key Claim

Hydrogen-like radial functions can be expressed as normalization, scale/power,
exponential decay, and an associated Laguerre polynomial factor. Finite radial
nodes occur at positive roots of the polynomial factor.

## Methodology

1. State the factor view of `R_{nl}(r)`.
2. Separate normalization, decay, origin behavior, and node-producing factor.
3. Work the `2s` example qualitatively: one radial zero.
4. Connect polynomial degree to `n - l - 1`.
5. Defer full derivation and normalization conventions.

## Primary Deliverable

One technical bridge paper with:

- radial-factor map;
- source map;
- `2s` example;
- node-location boundary;
- handoff to energy/configuration papers.

## Stage

`draft-started`

## Source Targets

- LibreTexts hydrogen radial wavefunction pages.
- MIT OCW hydrogen atom/radial equation lecture notes.
- Dunkl arXiv note for Laguerre orthogonality and hydrogen context.
- OpenStax hydrogen atom overview.

## Null Fallback

If special-function notation becomes too heavy, ROOT-10 remains a conceptual
bridge and leaves derivation to a technical appendix.

## Role-Review Gates

- Mathematical Custodian: polynomial-root and node-count claims.
- Geometric Builder: radial-factor figure.
- Source Custodian: special-function source labels.
- Symbolic Boundary Editor: no hard-shell imagery.
- Portfolio Boundary Editor: no visualization/tooling expansion.
