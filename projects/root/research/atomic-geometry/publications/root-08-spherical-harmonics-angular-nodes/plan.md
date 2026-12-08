# Plan: Spherical Harmonics and Angular Nodes

**Module:** atomic-geometry
**Track:** Quantum Form
**Position:** ROOT-08
**Venue:** ROOT essay series / quantum-geometry explainer
**Depends on:** ROOT-07

---

## Problem

ROOT-07 mapped `s p d f` to quantum numbers, but the lobe pictures remain
shallow until the angular functions and nodal surfaces are named. ROOT-08
explains angular shape without pretending to derive the full hydrogen atom.

## Key Claim

For hydrogen-like orbitals, the wavefunction separates into a radial part and
an angular part. The angular part is described by spherical harmonics
`Y_l^m(theta, phi)`. The quantum number `l` controls angular-node count, while
`m_l` selects orientation/basis information within the `2l + 1`-dimensional
angular family.

## Methodology

1. State the separated form `psi = R(r)Y_l^m(theta, phi)`.
2. Separate angular nodes from radial nodes.
3. Map `l = 0, 1, 2, 3` to `0, 1, 2, 3` angular nodes.
4. Explain `m_l` as basis/orientation information without overclaiming.
5. Defer radial functions and energy levels to later papers.

## Primary Deliverable

One angular-node essay with:

- separated wavefunction form;
- angular-node table;
- real/complex convention warning;
- schematic node figure;
- handoff to radial roots.

## Stage

`draft-started`

## Source Targets

- MIT OCW quantum mechanics notes for spherical harmonics and radial equation.
- OpenStax University Physics hydrogen atom section.
- LibreTexts hydrogen atom wavefunction separation.
- NIST notation for atomic state quantum numbers.

## Null Fallback

If spherical harmonic derivation becomes too heavy, ROOT-08 remains a guided
map and defers formal derivation to an appendix or later technical note.

## Role-Review Gates

- Mathematical Custodian: separated form, node count, and convention caveats.
- Geometric Builder: nodal-surface diagram.
- Source Custodian: quantum mechanics source labels.
- Symbolic Boundary Editor: no literalized orbital art.
- Portfolio Boundary Editor: keep visualization tooling deferred.
