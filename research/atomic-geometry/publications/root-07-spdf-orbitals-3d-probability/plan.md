# Plan: SPDF: Orbitals as 3D Probability Geometry

**Module:** atomic-geometry
**Track:** Quantum Form
**Position:** ROOT-07
**Venue:** ROOT essay series / quantum-geometry explainer
**Depends on:** ROOT-01, ROOT-02, ROOT-03

---

## Problem

Atomic orbitals are often shown as colored lobes with little explanation of
what the shapes mean. ROOT-07 opens the atomic branch by treating `s p d f` as
quantum-number and eigenfunction structure, not as tiny planetary paths.

## Key Claim

The `s p d f` families correspond to orbital angular momentum quantum numbers
`l = 0, 1, 2, 3`. Their 3D forms are probability-density surfaces shaped by
the angular part of wavefunctions, with nodes and symmetries governed by
spherical harmonics.

## Methodology

1. Map `n`, `l`, `m_l`, and `m_s` without overloading the reader.
2. Map `s p d f` to `l = 0, 1, 2, 3`.
3. Separate orbital shape sketches from exact probability density.
4. Explain angular nodes before radial nodes.
5. Use spectroscopy/chemistry sources only for the claims they support.

## Primary Deliverable

One source-gated atlas entry with:

- SPDF quantum-number table;
- 3D shape vocabulary;
- node taxonomy;
- source map;
- warning against solar-system atom imagery.

## Stage

`draft-started`

## Source Targets

- NIST atomic spectroscopy notation for quantum numbers and configurations.
- OpenStax chemistry/physics for accessible orbital and electron-configuration
  explanation.
- Quantum mechanics source for spherical harmonics/eigenfunction language.
- Later: computational chemistry or textbook source for real orbital surfaces.

## Null Fallback

If exact orbital visualization is too heavy for the first paper, ROOT-07
remains a notation-and-boundary paper and defers rendered 3D orbital surfaces.

## Role-Review Gates

- Mathematical Custodian: eigenfunction and quantum-number claims.
- Geometric Builder: 3D shape and node diagrams.
- Source Custodian: NIST/textbook/source classes.
- Symbolic Boundary Editor: no planetary or mystical atom imagery.
- Portfolio Boundary Editor: atomic branch stays docs-first until tooling is
  justified.
