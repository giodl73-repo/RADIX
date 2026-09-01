# ROOT-19 Plan

**Title:** Oxygen Ion Source Pass
**Position:** ROOT-19
**Status:** draft-started

## Problem

ROOT-18 created evidence cards for oxygen-family bond lengths. The open source
debt is that `O2+`, `O2-`, and `O2^2-` cannot be treated the same way. A
gas-phase dioxygen cation, a superoxide ion in a salt, and a peroxide O-O pair
inside a compound have different evidence contexts.

## Key Claim

ROOT can improve the oxygen-family source map by grading technical source
candidates without promoting every value to publication-ready status. The
source pass should identify which values are gas-phase molecular data, which
are compound-context structural data, and which remain teaching-only.

## Methodology

1. Review ROOT-17 and ROOT-18 cards.
2. Add a source-grade table for `O2+`, `O2`, `O2-`, and `O2^2-`.
3. Upgrade only the source status that the sources actually support.
4. Preserve draft-only status where context remains unresolved.
5. Record what ROOT should search next.

## Primary Deliverable

A source-pass note plus updates to the oxygen-family starter evidence cards.

## Source Targets

- AIP/JCP or equivalent spectroscopy source for `O2+`.
- NIST CCCBDB for neutral `O2`.
- Technical solid-state or crystallographic sources for KO2/superoxide and
  BaO2/peroxide context.
- Later primary crystallographic sources before publication.

## Null Fallback

If a source does not identify the species context clearly enough, keep the
value as draft-only and record the source as a candidate rather than evidence.

## Role-Review Gates

- Mathematical Custodian: no new model arithmetic is introduced.
- Geometric Builder: length values are not treated as construction lengths.
- Source Custodian: source grade and context are explicit.
- Symbolic Boundary Editor: no symbolic oxygen framing.
- Portfolio Boundary Editor: no data scraping or redistribution.

## Cross-Paper Interfaces

- Updates ROOT-18 starter evidence cards.
- Hardens ROOT-17's measured-trend source posture.
- Opens a future bibliography pass for primary crystallographic references.
