# ROOT-08 Findings

## From: spherical-harmonics source sweep, 2026-08-30

F-01. ROOT-08 should start with separation of variables:
`psi(r, theta, phi) = R(r)Y_l^m(theta, phi)`. This immediately separates
radial structure from angular structure.

F-02. The paper should explain angular nodes before radial nodes. That matches
ROOT-07's need to deepen `s p d f` shapes without entering full radial
wavefunction math.

F-03. `l` is the clean shape-control quantum number for this level of
explanation: `s`, `p`, `d`, and `f` correspond to `0`, `1`, `2`, and `3`
angular nodes respectively.

F-04. `m_l` is subtle. It indexes states within the angular family, but common
chemistry drawings use real linear combinations. ROOT needs a convention
warning before showing exact orbital pictures.

F-05. Hydrogen-like exactness is a boundary. Many-electron orbitals require
approximations, effective potentials, and chemistry-specific context.

F-06. This is a strong ROOT topic because roots re-enter as allowed solutions:
nodes are zero sets of constrained wavefunctions.

## Blocking Items

- B-01. Resolved for draft stage: add separated wavefunction framing.
- B-02. Resolved for draft stage: add angular-node table and schematic figure.
- B-03. Deferred: real spherical harmonics source.
- B-04. Deferred: radial-node formula and Laguerre roots.

## Ready To Draft

ROOT-08 can be a compact but meaningful bridge from SPDF labels to actual
wavefunction geometry. It should stop before radial equations.
