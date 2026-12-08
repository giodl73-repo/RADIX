# ROOT-11 Source Cluster

Paper: `root-11-shells-configurations-spectral-evidence`
Title: Shells, Configurations, and Spectral Evidence

## Claim Support Map

| Claim | Label | Source support | Risk |
|---|---|---|---|
| Shells group electrons with the same principal quantum number `n`. | cited source claim | NIST compendium. | Many-electron context, not pure hydrogen exactness. |
| Subshells group electrons with the same `n` and `l`. | cited source claim | NIST compendium; OpenStax. | Avoid confusing subshell with individual orbital. |
| A subshell has `2l + 1` orbital orientations and capacity `2(2l + 1)` electrons. | theorem / cited source claim | ROOT-07; OpenStax; Pauli principle. | Spin capacity assumes two spin states per spatial orbital. |
| Electron configurations record occupancy such as `1s^2 2s^2 2p^6`. | notation / cited source claim | NIST; OpenStax. | Superscript notation has spectroscopy conventions. |
| Aufbau, Pauli exclusion, and Hund's rule guide predicted configurations. | model/rule claim | OpenStax Chemistry 2e. | Rules have exceptions and are not geometric derivations. |
| NIST ASD provides evaluated data for atomic energy levels, wavelengths, and transition probabilities. | data-source claim | NIST ASD. | Data interpretation requires spectroscopy expertise. |

## Primary and Reference Sources

| Source | Source class | Use in paper |
|---|---|---|
| NIST, "Atomic States, Shells, and Configurations," https://www.nist.gov/pml/atomic-spectroscopy-compendium-basic-ideas-notation-data-and-formulas/atomic-spectroscopy-10 | standards/reference | Shell/subshell/configuration definitions and notation. |
| NIST Atomic Spectra Database, https://www.nist.gov/pml/atomic-spectra-database | evaluated database | Evidence layer for energy levels, wavelengths, and transition probabilities. |
| NIST ASD Lines Form, https://physics.nist.gov/PhysRefData/ASD/lines_form.html | evaluated database interface | Later line-query workflow. |
| NIST ASD Energy Levels Form, https://physics.nist.gov/PhysRefData/ASD/levels_form.html | evaluated database interface | Later level/configuration workflow. |
| OpenStax Chemistry 2e, "Electronic Structure of Atoms (Electron Configurations)," https://openstax.org/books/chemistry-2e/pages/6-4-electronic-structure-of-atoms-electron-configurations | open textbook | Aufbau, Pauli, Hund, configurations, and exceptions. |
| OpenStax Chemistry 2e, Chapter 6 Summary, https://openstax.org/books/chemistry-2e/pages/6-summary | open textbook summary | Concise wording for filling order and rule boundaries. |

## Source-Custody Notes

- Configuration diagrams are bookkeeping plus model assumptions, not literal
  pictures of electron motion.
- The Madelung/Aufbau order is a predictive rule with known exceptions.
- NIST evaluated data should anchor real atomic levels before ROOT makes
  element-specific claims.
- Transition metals, ions, relativistic effects, and fine structure require
  later scoped papers.

## Next Source Tasks

1. Add one worked NIST ASD lookup example for a simple atom.
2. Decide whether ROOT-12 should cover electron-configuration exceptions or
   molecular orbitals.
3. Add a glossary for shell, subshell, orbital, level, term, and configuration.
