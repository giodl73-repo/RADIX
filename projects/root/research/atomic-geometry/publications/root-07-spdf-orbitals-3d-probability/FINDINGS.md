# ROOT-07 Findings

## From: atomic-structure source sweep, 2026-08-30

F-01. `s p d f` is best introduced through angular momentum quantum number
`l`: `s = 0`, `p = 1`, `d = 2`, `f = 3`.

F-02. The principal quantum number `n` governs shell level and constrains
allowed `l` values. For a given shell, `l` runs from `0` to `n - 1`.

F-03. For each `l`, the magnetic quantum number `m_l` has `2l + 1` possible
values, which is why `p` has three orientations and `d` has five.

F-04. Orbital shapes should be described as probability geometry from
wavefunctions, not as physical paths followed by electrons.

F-05. The real chemistry drawings of `p_x`, `p_y`, `p_z` and common `d`
orbitals are real combinations of angular functions. ROOT should not confuse
those sketches with the complex spherical harmonic basis without explanation.

F-06. This branch reconnects to ROOT's root thesis through eigenvalue problems:
allowed atomic states arise from constrained solutions, not arbitrary pictures.

F-07. A 3D orbital viewer is tempting, but the first paper should remain
docs-first until normalization, radial functions, and source conventions are
stable.

## Blocking Items

- B-01. Resolved for draft stage: define SPDF as quantum-number vocabulary.
- B-02. Resolved for draft stage: add schematic SPDF figure.
- B-03. Deferred: rigorous hydrogen wavefunction derivation.
- B-04. Deferred: rendered 3D orbital viewer.

## Ready To Draft

ROOT-07 can open atomic geometry if it keeps shape, probability, notation, and
source class separate. It should be a boundary/atlas entry before it becomes a
visualization project.
