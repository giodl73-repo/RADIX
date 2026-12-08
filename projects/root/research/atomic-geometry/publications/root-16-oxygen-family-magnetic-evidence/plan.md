# ROOT-16 Plan

**Title:** Oxygen Family as Magnetic Evidence
**Position:** ROOT-16
**Status:** draft-started

## Problem

ROOT-15 used oxygen as the first evidence hook for molecular-orbital counting.
The next step is to make that hook deeper without pretending that a small table
is a full quantum-chemistry calculation.

## Key Claim

For the oxygen family `O2+`, `O2`, `O2-`, and `O2^2-`, the introductory
molecular-orbital model places the changing electrons in antibonding pi
orbitals. That changes bond order and predicts the qualitative magnetic state:
unpaired electrons imply paramagnetism; all paired electrons imply
diamagnetism.

## Methodology

1. State the oxygen-family occupancy model and its source boundary.
2. Count antibonding pi-star occupancy across the four species.
3. Convert the counts into bond order.
4. Record the predicted unpaired-electron count.
5. Keep measured bond length, bond energy, and magnetic susceptibility out of
   scope until a later evidence table.

## Primary Deliverable

A working draft plus one figure showing:

- species;
- pi-star occupancy;
- bond order;
- unpaired-electron count;
- qualitative magnetic prediction.

## Source Targets

- OpenStax Chemistry 2e for introductory molecular-orbital diagrams, bond
  order, and oxygen paramagnetism.
- LibreTexts for oxygen, peroxide, superoxide, and dioxygen cation bond-order
  trends.
- A later technical quantum-chemistry source before publication release.

## Null Fallback

If source custody for the ion series is not strong enough, keep only neutral
`O2` in ROOT-16 and move the ion comparison to a later technical note.

## Role-Review Gates

- Mathematical Custodian: bond-order arithmetic and electron counts are
  internally consistent.
- Geometric Builder: orbital boxes are occupancy diagrams, not paths or
  physical lobe measurements.
- Source Custodian: the oxygen-family ion trend is source-tied.
- Symbolic Boundary Editor: oxygen is evidence, not a metaphor.
- Portfolio Boundary Editor: no computational chemistry dependency is added.

## Cross-Paper Interfaces

- Depends on ROOT-14 for bonding and antibonding molecular-orbital language.
- Depends on ROOT-15 for bond-order counting.
- Opens ROOT-17 for measured bond length and bond energy evidence.
