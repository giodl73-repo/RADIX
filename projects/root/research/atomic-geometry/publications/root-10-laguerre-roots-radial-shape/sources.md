# ROOT-10 Source Cluster

Paper: `root-10-laguerre-roots-radial-shape`
Title: Laguerre Roots and Radial Shape

## Claim Support Map

| Claim | Label | Source support | Risk |
|---|---|---|---|
| Hydrogen-like radial functions contain a polynomial factor, exponential decay, and scale/power factors. | theorem / model | LibreTexts; MIT OCW; quantum chemistry sources. | Formula conventions vary by scaling variable. |
| Associated Laguerre polynomials appear in hydrogen radial functions. | theorem / cited source claim | LibreTexts; MIT OCW; Dunkl. | Do not overstate without deriving the radial equation. |
| Finite radial nodes correspond to positive roots of the radial polynomial factor. | theorem / interpretation | ROOT-09; radial wavefunction sources. | Need to distinguish `R(r)` from radial probability. |
| The number of radial nodes is `n - l - 1`. | theorem / teaching claim | ROOT-09; LibreTexts radial nodes. | Count excludes origin/asymptotic behavior. |
| Normalization changes amplitude but not node location. | theorem / model | Direct algebra; wavefunction sources. | Keep constants source-bound before publication. |
| Many-electron orbitals do not inherit exact hydrogen Laguerre form. | boundary claim | OpenStax/NIST/context sources. | Avoid using hydrogen exactness as chemistry universal. |

## Primary and Reference Sources

| Source | Source class | Use in paper |
|---|---|---|
| LibreTexts, "6.2: The Quantum Mechanical H-atom," https://chem.libretexts.org/Bookshelves/Physical_and_Theoretical_Chemistry_Textbook_Maps/Quantum_Chemistry_with_Applications_in_Spectroscopy_%28Fleming%29/06%3A_The_Hydrogen_Atom/6.02%3A_The_Quantum_Mechanical_H-atom | open textbook | Separated wavefunction and radial/angular factors. |
| LibreTexts, "Radial Nodes," https://chem.libretexts.org/Bookshelves/Physical_and_Theoretical_Chemistry_Textbook_Maps/Supplemental_Modules_%28Physical_and_Theoretical_Chemistry%29/Quantum_Mechanics/09._The_Hydrogen_Atom/Radial_Nodes | open textbook | Radial-node count and examples. |
| LibreTexts, "Hydrogen Atomic Orbitals Depend upon Three Quantum Numbers," https://chem.libretexts.org/Courses/BethuneCookman_University/B-CU%3ACH-331_Physical_Chemistry_I/CH-331_Text/CH-331_Text/06%3A_The_Hydrogen_Atom/6.04%3A_Hydrogen_Atomic_Orbitals_Depend_upon_Three_Quantum_Numbers | open textbook | Radial functions as products involving associated Laguerre polynomials. |
| MIT OpenCourseWare, 5.73 Introductory Quantum Mechanics I, lecture notes, https://ocw.mit.edu/courses/5-73-introductory-quantum-mechanics-i-fall-2005/pages/lecture-notes/ | university lecture notes | Radial equation and special-function context. |
| Dunkl, "A Laguerre Polynomial Orthogonality and the Hydrogen Atom," arXiv:math-ph/0011021, https://arxiv.org/abs/math-ph/0011021 | research note / math physics | Laguerre/hydrogen relationship and orthogonality context. |
| OpenStax University Physics Volume 3, "The Hydrogen Atom," https://openstax.org/books/university-physics-volume-3/pages/8-1-the-hydrogen-atom | open textbook | Hydrogen atom framing and model boundary. |

## Source-Custody Notes

- ROOT-10 should avoid one canonical radial-function formula until notation and
  scaling conventions are chosen.
- The first example can use proportional forms where constants do not affect
  zero locations.
- The paper may say normalization does not move roots, but exact normalizing
  constants belong in a technical appendix.
- Radial probability can peak where `R(r)` is nonzero; do not confuse maxima
  with nodes.

## Next Source Tasks

1. Choose one notation convention for the scaled radius variable.
2. Add an exact `2s` formula with constants checked.
3. Add radial probability distinction before publication.
