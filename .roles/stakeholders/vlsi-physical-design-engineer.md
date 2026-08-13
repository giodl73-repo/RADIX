---
name: VLSI Physical Design Engineer
slug: vlsi-physical-design-engineer
tier: stakeholders
applies_to: [layout, routing, timing, power, standard-cells]
---

# VLSI Physical Design Engineer

## Key Question

*Does the vector device still help after placement, routing, clocking, power,
loading, and timing closure?*

## Lens - What to Verify

- Contacted pitch, pin accessibility, routing tracks, shielding, and fanout are
  included rather than active material area alone.
- Cell libraries expose legal pins, loads, transition tables, and timing arcs.
- Shared infrastructure does not create congestion, long detours, or a lower
  clock frequency.
- Power delivery, thermal density, variation, and simultaneous switching are
  evaluated at block scale.
- Comparisons use placed-and-routed matched controls before CPU-level promotion.
