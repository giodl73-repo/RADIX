# ROOT-21 Plan

**Title:** Oxygen Exact-Field Extraction
**Position:** ROOT-21
**Status:** draft-started

## Problem

ROOT-20 named source targets for the oxygen-family measurement rows. The next
failure mode is premature upgrade: copying a number into ROOT-18 cards without
recording the exact source field, method, context, and blocker.

## Key Claim

ROOT should require an exact-field extraction worksheet before any
oxygen-family measurement row is upgraded. A source target is not enough; the
row needs a recorded field, unit, context, source class, and allowed claim.

## Methodology

1. Keep ROOT-17 as a teaching trend.
2. Keep ROOT-18 evidence cards as draft or conditional until field extraction.
3. Define extraction states for each oxygen-family row.
4. Add a row-by-row worksheet with required fields and blockers.
5. Defer value upgrades until full source inspection is complete.

## Primary Deliverable

An exact-field extraction worksheet plus a review draft that makes source
promotion rules explicit.

## Source Targets

- NIST CCCBDB neutral `O2` experimental-data page.
- AIP/JCP `O2+` source chain.
- Acta Crystallographica alpha-KO2 source target.
- BaO2 single-crystal structural source target.

## Null Fallback

If full source inspection is unavailable, the row remains `target named` or
`technical candidate`; ROOT records the blocker and does not upgrade the
measurement card.

## Role-Review Gates

- Mathematical Custodian: no measured value is inferred from bond-order
  arithmetic.
- Geometric Builder: measurement context is not collapsed into model geometry.
- Source Custodian: exact field, unit, source class, and allowed claim are
  required before upgrade.
- Symbolic Boundary Editor: no symbolic oxygen interpretation.
- Portfolio Boundary Editor: no scraping, data mirroring, or public release.

## Cross-Paper Interfaces

- Governs ROOT-18 starter-card upgrades.
- Implements ROOT-20's reference matrix.
- Opens future row-specific extraction pulses.
