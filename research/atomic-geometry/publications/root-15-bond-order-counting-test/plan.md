# ROOT-15 Plan

**Title:** Bond Order as a Counting Test
**Position:** ROOT-15
**Status:** draft-started

## Problem

ROOT-14 introduced molecular orbitals as wave combinations. The next question
is whether the diagram language can make a checked prediction instead of only
showing appealing shapes.

## Key Claim

Bond order is an introductory molecular-orbital counting rule:

```text
bond order = (bonding electrons - antibonding electrons) / 2
```

It helps explain why `H2` is stable while `He2` is not a normal bound molecule,
and why `O2` has two unpaired electrons in its MO description.

## Methodology

1. Restate bonding and antibonding occupancy from ROOT-14.
2. Build a molecule table for `H2`, `He2`, `N2`, `O2`, and `F2`.
3. Separate bond order from bond energy, bond length, and full computation.
4. Use `O2` paramagnetism as the evidence hook.

## Primary Deliverable

A working draft plus one table-style figure showing:

- molecule;
- valence-electron count;
- bonding and antibonding count;
- bond order;
- expected magnetic behavior at the introductory MO level.

## Source Targets

- OpenStax Chemistry 2e for MO theory, bond order, and O2 paramagnetism.
- LibreTexts for the oxygen paramagnetism case and bond-order trends.
- MIT OCW for teaching-level molecular-orbital and paramagnetism framing.

## Null Fallback

If second-row orbital ordering becomes too source-sensitive, ROOT-15 falls back
to `H2` and `He2` only and leaves `N2`, `O2`, and `F2` for a later source-gated
table.

## Role-Review Gates

- Mathematical Custodian: formula and counting rule are clear.
- Geometric Builder: figure does not imply electron paths.
- Source Custodian: `O2` paramagnetism is cited and not overgeneralized.
- Symbolic Boundary Editor: no hidden-code or mystical bond framing.
- Portfolio Boundary Editor: no computational chemistry dependency.

## Cross-Paper Interfaces

- Depends on ROOT-14 for LCAO and bonding/antibonding language.
- Opens ROOT-16 for sigma/pi orbital ordering and oxygen as a focused evidence
  case.
- Opens later measured-evidence work for bond length and dissociation energy.
