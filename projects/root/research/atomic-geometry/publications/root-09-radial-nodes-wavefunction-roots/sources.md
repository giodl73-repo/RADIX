# ROOT-09 Source Cluster

Paper: `root-09-radial-nodes-wavefunction-roots`
Title: Radial Nodes and Wavefunction Roots

## Claim Support Map

| Claim | Label | Source support | Risk |
|---|---|---|---|
| Hydrogen-like wavefunctions separate into radial and angular parts. | theorem / model | ROOT-08; OpenStax; LibreTexts; MIT OCW. | Do not generalize exact hydrogen formulas to all atoms. |
| Total node count for hydrogen-like orbitals is `n - 1`. | theorem / teaching claim | LibreTexts radial nodes; OpenStax. | Publication should cite a rigorous quantum mechanics source if proving. |
| Angular node count is `l`. | theorem / teaching claim | ROOT-08; OpenStax/LibreTexts. | Keep angular and radial zero sets distinct. |
| Radial node count is `n - l - 1`. | theorem / teaching claim | LibreTexts radial nodes; OpenStax-style teaching sources. | Count excludes `r = 0` and asymptotic behavior. |
| Radial nodes are spherical surfaces where `R(r) = 0`. | theorem / visualization claim | LibreTexts radial nodes; hydrogen wavefunction sources. | Do not call nodes hard shells or barriers. |
| Radial functions involve associated Laguerre polynomials. | theorem / deferred derivation | MIT OCW; hydrogen-like wavefunction sources. | Defer full derivation unless source chain is strong. |

## Primary and Reference Sources

| Source | Source class | Use in paper |
|---|---|---|
| OpenStax University Physics Volume 3, "The Hydrogen Atom," https://openstax.org/books/university-physics-volume-3/pages/8-1-the-hydrogen-atom | open textbook | Hydrogen atom wavefunction context and quantum-number framing. |
| LibreTexts, "Radial Nodes," https://chem.libretexts.org/Bookshelves/Physical_and_Theoretical_Chemistry_Textbook_Maps/Supplemental_Modules_%28Physical_and_Theoretical_Chemistry%29/Quantum_Mechanics/09._The_Hydrogen_Atom/Radial_Nodes | open textbook | Radial-node formula, examples, and zero-probability wording. |
| LibreTexts, "The Schrodinger Wave Equation for the Hydrogen Atom," https://chem.libretexts.org/Bookshelves/Physical_and_Theoretical_Chemistry_Textbook_Maps/Physical_Chemistry_for_the_Biosciences_%28LibreTexts%29/11%3A_Quantum_Mechanics_and_Atomic_Structure/11.10%3A_The_Schrodinger_Wave_Equation_for_the_Hydrogen_Atom | open textbook | Separated hydrogen wavefunction and radial/angular context. |
| MIT OpenCourseWare, 5.73 Introductory Quantum Mechanics I, lecture notes, https://ocw.mit.edu/courses/5-73-introductory-quantum-mechanics-i-fall-2005/pages/lecture-notes/ | university lecture notes | Radial equation and spherical-coordinate context. |
| NIST, "Atomic States, Shells, and Configurations," https://www.nist.gov/pml/atomic-spectroscopy-compendium-basic-ideas-notation-data-and-formulas/atomic-spectroscopy-10 | standards/reference | Quantum-number notation and spectroscopy vocabulary. |

## Source-Custody Notes

- ROOT-09 is hydrogen-like unless explicitly labeled otherwise.
- Radial nodes are roots of the radial factor, not physical shells.
- The figure may show spherical node surfaces, but those surfaces are
  schematic.
- Associated Laguerre polynomial details are a next-source task, not a draft
  claim.

## Next Source Tasks

1. Add a rigorous quantum mechanics source for the radial equation solution.
2. Add associated Laguerre notation only after checking normalization
   conventions.
3. Decide whether ROOT-10 should cover energy levels or electron
   configurations first.
