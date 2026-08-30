# ROOT-07 Source Cluster

Paper: `root-07-spdf-orbitals-3d-probability`
Title: SPDF: Orbitals as 3D Probability Geometry

## Claim Support Map

| Claim | Label | Source support | Risk |
|---|---|---|---|
| Atomic states/orbitals are described by quantum numbers including `n`, `l`, `m_l`, and spin terms. | cited source claim | NIST atomic spectroscopy; OpenStax. | Keep notation conventions explicit. |
| `s p d f` correspond to `l = 0, 1, 2, 3`. | cited source claim | NIST/OpenStax quantum-number tables. | Avoid implying only four `l` values exist. |
| An orbital is not an electron path; it is tied to probability density from a wavefunction. | cited source claim / model | OpenStax; quantum mechanics sources. | Avoid overvisualizing exact surfaces. |
| Orbital angular shapes are governed by spherical harmonics. | theorem / model | Quantum mechanics and spherical harmonics sources. | Normalization and real/complex conventions vary. |
| For a given `l`, there are `2l + 1` allowed `m_l` values. | theorem / cited source claim | NIST/OpenStax quantum number definitions. | Chemistry orbitals usually use real combinations. |
| Orbital diagrams are isosurfaces or sketches of probability, not hard containers. | interpretation / visualization rule | OpenStax; visualization conventions. | Must label diagrams as schematic. |

## Primary and Reference Sources

| Source | Source class | Use in paper |
|---|---|---|
| NIST, "Atomic States, Shells, and Configurations," https://www.nist.gov/pml/atomic-spectroscopy-compendium-basic-ideas-notation-data-and-formulas/atomic-spectroscopy-10 | standards/reference | Quantum numbers, atomic state notation, and spectroscopy vocabulary. |
| NIST Atomic Spectra Database, https://www.nist.gov/pml/atomic-spectra-database | standards/database | Later evidence source for actual atomic levels and transitions. |
| OpenStax Chemistry 2e, "Development of Quantum Theory," https://openstax.org/books/chemistry-2e/pages/6-3-development-of-quantum-theory | open textbook | Accessible explanation of orbitals and quantum model. |
| OpenStax Chemistry 2e, "Electronic Structure of Atoms," https://openstax.org/books/chemistry-2e/pages/6-4-electronic-structure-of-atoms-electron-configurations | open textbook | Electron configuration, subshell ordering, and SPDF terminology. |
| OpenStax College Physics 2e, "Quantum Numbers and Rules," https://openstax.org/books/college-physics-2e/pages/30-8-quantum-numbers-and-rules | open textbook | Quantum-number definitions across physics/chemistry. |

## Source-Custody Notes

- ROOT-07 may draw schematic orbital families, but must not present them as
  exact computed surfaces.
- SPDF letter names come from spectroscopy vocabulary; later history should be
  sourced before publication.
- Hydrogen-like orbitals are mathematically cleaner than many-electron atoms.
  Do not transfer hydrogen exactness to all atoms.
- If using spherical harmonics, name whether complex harmonics or real orbital
  combinations are being discussed.

## Next Source Tasks

1. Add a rigorous quantum mechanics source for spherical harmonics in hydrogen.
2. Add an open visualization source for orbital isosurfaces.
3. Decide whether ROOT should build a small Three.js orbital viewer later.
