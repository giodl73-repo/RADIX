# ROOT-08 Source Cluster

Paper: `root-08-spherical-harmonics-angular-nodes`
Title: Spherical Harmonics and Angular Nodes

## Claim Support Map

| Claim | Label | Source support | Risk |
|---|---|---|---|
| Hydrogen-like wavefunctions separate into radial and angular factors. | theorem / model | MIT OCW; OpenStax; LibreTexts. | Hydrogen-like exactness must not be generalized to all atoms. |
| The angular part is described by spherical harmonics `Y_l^m`. | theorem / model | MIT OCW; LibreTexts. | Conventions and normalization vary. |
| `l` determines angular-node count. | theorem / teaching claim | OpenStax/LibreTexts; quantum mechanics texts. | State as hydrogen-like angular model, not every visualization. |
| `m_l` has values `-l` through `l`, giving `2l + 1` states. | theorem / cited source claim | NIST; OpenStax. | Real chemistry orbitals are often linear combinations. |
| Real orbital pictures differ from complex spherical harmonic basis functions. | visualization/convention claim | Quantum chemistry sources needed before publication. | Do not overstate without a stronger source. |
| Radial nodes depend on `n` and `l`, not just `l`. | theorem / deferred | OpenStax/LibreTexts; later ROOT-09. | Keep radial math out of this paper unless sourced. |

## Primary and Reference Sources

| Source | Source class | Use in paper |
|---|---|---|
| MIT OpenCourseWare, 5.73 Introductory Quantum Mechanics I, lecture notes, https://ocw.mit.edu/courses/5-73-introductory-quantum-mechanics-i-fall-2005/pages/lecture-notes/ | university lecture notes | Spherical polar coordinates, orbital angular momentum, spherical harmonics, and radial equation. |
| OpenStax University Physics Volume 3, "The Hydrogen Atom," https://openstax.org/books/university-physics-volume-3/pages/8-1-the-hydrogen-atom | open textbook | Hydrogen wavefunctions, quantum numbers, probability framing. |
| OpenStax University Physics Volume 3, Chapter 8 summary, https://openstax.org/books/university-physics-volume-3/pages/8-summary | open textbook | Summary of Schrödinger model vs Bohr model and quantum-number claims. |
| LibreTexts, "The Schrodinger Wave Equation for the Hydrogen Atom," https://chem.libretexts.org/Bookshelves/Physical_and_Theoretical_Chemistry_Textbook_Maps/Physical_Chemistry_for_the_Biosciences_%28LibreTexts%29/11%3A_Quantum_Mechanics_and_Atomic_Structure/11.10%3A_The_Schrodinger_Wave_Equation_for_the_Hydrogen_Atom | open textbook | Separated hydrogen wavefunction and angular probability language. |
| NIST, "Atomic States, Shells, and Configurations," https://www.nist.gov/pml/atomic-spectroscopy-compendium-basic-ideas-notation-data-and-formulas/atomic-spectroscopy-10 | standards/reference | Quantum-number notation and allowed values. |

## Source-Custody Notes

- ROOT-08 may state the separated hydrogen-like form, but full derivation is
  deferred.
- "Angular node" must be tied to zeros of the angular part or resulting nodal
  surfaces, not to lobe count alone.
- Real `p_x`, `p_y`, `p_z` pictures are basis choices. They should not be
  confused with individual complex `Y_l^m` functions.
- Radial roots and Laguerre-polynomial structure belong in ROOT-09.

## Next Source Tasks

1. Add a rigorous source for real spherical harmonics used in chemistry.
2. Add a source for radial-node count `n - l - 1`.
3. Decide whether ROOT-08 needs a proof appendix or a visualization glossary.
