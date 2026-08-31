# ROOT-17 Plan

**Title:** Oxygen Family Measured Trend
**Position:** ROOT-17
**Status:** draft-started

## Problem

ROOT-16 showed the oxygen family as a qualitative molecular-orbital counting
case. The next question is whether the count tracks measured chemistry without
turning a teaching rule into a universal formula.

## Key Claim

In the oxygen-family sequence `O2+`, `O2`, `O2-`, and `O2^2-`, the
introductory molecular-orbital bond-order sequence predicts the direction of
the measured bond-length trend: higher bond order corresponds to shorter O-O
distance inside this controlled family.

## Methodology

1. Preserve ROOT-16's occupancy and bond-order sequence.
2. Add source-cited O-O bond-length values as a trend table.
3. Distinguish measured length from bond-order arithmetic.
4. Treat bond energy as a deferred comparison because the ion-family values
   need stronger source custody.
5. Keep magnetic susceptibility quantitative claims out of scope.

## Primary Deliverable

A working draft plus one figure/table that aligns:

- species;
- bond order;
- teaching-level O-O bond length;
- qualitative length trend;
- source-custody status.

## Source Targets

- LibreTexts oxygen molecular-orbital page for the teaching-level oxygen-family
  length trend.
- NIST CCCBDB for evaluated neutral `O2` geometric and spectroscopic data.
- A later technical source for ion-specific bond lengths and dissociation
  energies before publication.

## Null Fallback

If ion-specific measured values cannot be source-gated cleanly, ROOT-17 keeps
only the order relation:

```text
O2+ < O2 < O2- < O2^2-
```

and defers numerical lengths to an evidence appendix.

## Role-Review Gates

- Mathematical Custodian: no equation claims measured length as a direct
  function of bond order.
- Geometric Builder: figure shows trend, not molecular-scale measurement
  precision beyond the cited values.
- Source Custodian: every numerical value names source class and publication
  readiness.
- Symbolic Boundary Editor: no symbolic meaning is attached to oxygen.
- Portfolio Boundary Editor: no computational chemistry tooling dependency.

## Cross-Paper Interfaces

- Depends on ROOT-16 for oxygen-family occupancy and qualitative magnetism.
- Opens a later measured-data appendix for bond energies and magnetic
  susceptibility only after source custody improves.
