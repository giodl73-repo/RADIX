# Plan: Radial Nodes and Wavefunction Roots

**Module:** atomic-geometry
**Track:** Quantum Form
**Position:** ROOT-09
**Venue:** ROOT essay series / quantum-geometry explainer
**Depends on:** ROOT-07, ROOT-08

---

## Problem

ROOT-08 explained angular nodes, but orbital depth also changes with the radial
factor. ROOT-09 explains how roots re-enter literally as radii where the radial
wavefunction becomes zero.

## Key Claim

For hydrogen-like orbitals, total nodes are `n - 1`, angular nodes are `l`,
and radial nodes are `n - l - 1`. Radial nodes are spherical zero surfaces
where the radial factor `R(r)` vanishes.

## Methodology

1. Restate separated form `psi = R(r)Y_l^m(theta, phi)`.
2. Define total, angular, and radial nodes.
3. Derive radial-node count by subtraction: `(n - 1) - l`.
4. Compare low orbitals: `1s`, `2s`, `2p`, `3s`, `3p`, `3d`.
5. Defer associated Laguerre polynomial derivation.

## Primary Deliverable

One radial-node atlas entry with:

- node-count formula;
- low-orbital table;
- schematic radial shell figure;
- source map;
- boundary against literal shell-wall imagery.

## Stage

`draft-started`

## Source Targets

- OpenStax University Physics hydrogen atom section.
- LibreTexts radial nodes and hydrogen wavefunction pages.
- MIT OCW quantum mechanics notes for radial equation context.
- NIST notation for quantum numbers.

## Null Fallback

If the radial equation is too heavy for this paper, ROOT-09 remains a
node-count and source-boundary essay and defers derivation to a technical note.

## Role-Review Gates

- Mathematical Custodian: node formulas and examples.
- Geometric Builder: radial shell visualization.
- Source Custodian: hydrogen-like and many-electron boundaries.
- Symbolic Boundary Editor: no literal hard-shell claim.
- Portfolio Boundary Editor: no runtime orbital viewer yet.
