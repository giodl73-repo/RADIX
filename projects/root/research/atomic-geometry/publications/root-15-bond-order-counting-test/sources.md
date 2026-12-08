# ROOT-15 Source Cluster

## Claim Map

| Claim | Source class | Sources | Boundary |
|---|---|---|---|
| Bond order in MO theory can be computed as half the difference between bonding and antibonding electrons. | textbook / open textbook | OpenStax Chemistry 2e; LibreTexts. | Introductory counting rule, not full bond-energy calculation. |
| `H2` has bond order 1 and `He2` has bond order 0 in the simple MO model. | textbook / lecture | OpenStax; MIT OCW. | Simple first-row examples; excludes weak van der Waals helium species. |
| `O2` has two unpaired electrons in antibonding pi molecular orbitals and is paramagnetic. | textbook / lecture | OpenStax; LibreTexts; MIT OCW. | Qualitative MO explanation; quantitative magnetic susceptibility is out of scope. |
| Higher bond order often correlates with shorter/stronger bonds across related diatomics. | textbook / source claim | LibreTexts oxygen-family trend pages. | Correlation within comparable series, not universal law. |

## Sources

| Source | Class | Used for |
|---|---|---|
| OpenStax Chemistry 2e, "Molecular Orbital Theory," https://openstax.org/books/chemistry-2e/pages/8-4-molecular-orbital-theory | open textbook | MO theory, bond order formula, H2/He2 examples, oxygen paramagnetism. |
| OpenStax Chemistry 2e, "Key Terms," https://openstax.org/books/chemistry-2e/pages/8-key-terms | open textbook glossary | Concise definitions of bonding orbital, antibonding orbital, and bond order. |
| LibreTexts, "Molecular Orbital Theory Predicts that Molecular Oxygen is Paramagnetic," https://chem.libretexts.org/Courses/Pacific_Union_College/Quantum_Chemistry/09%3A_Chemical_Bonding_in_Diatomic_Molecules/9.10%3A_Molecular_Orbital_Theory_Predicts_that_Molecular_Oxygen_is_Paramagnetic | open educational text | O2 unpaired-electron case, bond-order trend across oxygen species. |
| LibreTexts, "Molecular Orbital Theory," https://chem.libretexts.org/Bookshelves/Physical_and_Theoretical_Chemistry_Textbook_Maps/Supplemental_Modules_%28Physical_and_Theoretical_Chemistry%29/Quantum_Mechanics/11%3A_Molecules/Molecular_Orbital_Theory | open educational text | MO theory background and oxygen paramagnetism framing. |
| MIT OpenCourseWare, "Hybridized & Molecular Orbitals; Paramagnetism," https://ocw.mit.edu/courses/3-091sc-introduction-to-solid-state-chemistry-fall-2010/pages/bonding-and-molecules/10--hybridized-molecular-orbitals-paramagnetism/ | university course material | Teaching-level bridge from MO diagrams to paramagnetism. |

## Working Inferences

- ROOT-15 can use `H2` and `He2` as the cleanest count examples.
- ROOT-15 can use `O2` as the first evidence stress test because unpaired
  electrons explain paramagnetism where a simple Lewis picture hides the issue.
- ROOT-15 should not claim that bond order alone predicts measured bond energy.

## Open Checks

1. Add a technical quantum chemistry source before publication.
2. Decide whether the table should count valence electrons only or show core
   electrons in a separate note.
3. Move detailed `N2`, `O2`, `F2` orbital ordering into ROOT-16 if needed.
