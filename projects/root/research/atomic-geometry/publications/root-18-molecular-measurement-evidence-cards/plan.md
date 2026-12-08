# ROOT-18 Plan

**Title:** Molecular Measurement Evidence Cards
**Position:** ROOT-18
**Status:** draft-started

## Problem

ROOT-17 introduced measured oxygen-family bond lengths, but it also exposed a
source-custody problem: molecular measurements are not just numbers. A value
can depend on species charge, phase, electronic state, method, temperature,
compound context, and database convention.

## Key Claim

Before ROOT promotes a molecular measurement into a publication claim, it
should record a molecular evidence card that identifies the species, property,
state, method or source class, value, unit, uncertainty when available, and
allowed claim.

## Methodology

1. Extend the ROOT-13 atomic lookup discipline to molecules.
2. Define a Markdown evidence-card template.
3. Add oxygen-family starter cards with source-custody status.
4. Separate measured properties from model quantities.
5. Mark missing context as a blocker rather than filling it by inference.

## Primary Deliverable

A working draft plus a reusable evidence-card template for molecular measured
claims.

## Source Targets

- NIST CCCBDB for evaluated molecular data where available.
- NIST Chemistry WebBook for thermochemistry and spectra when appropriate.
- LibreTexts only as teaching-source support, not final measurement authority.
- Technical literature for molecular ions and charged species.

## Null Fallback

If a measured value lacks species, context, and source class, ROOT may keep it
as a teaching note but may not use it as publication evidence.

## Role-Review Gates

- Mathematical Custodian: distinguishes model quantities from measured
  quantities.
- Geometric Builder: units and molecule labels are explicit.
- Source Custodian: source class, retrieval path, and claim license are
  recorded.
- Symbolic Boundary Editor: no symbolic reading is attached to measurements.
- Portfolio Boundary Editor: no scraping or data redistribution dependency.

## Cross-Paper Interfaces

- Extends ROOT-13's evidence-card workflow.
- Governs ROOT-17's oxygen-family measured trend.
- Opens later data appendices for bond length, bond energy, and magnetic
  susceptibility.
