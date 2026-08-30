# ROOT-14 Source Cluster

Paper: `root-14-molecular-orbitals-wave-combinations`
Title: Molecular Orbitals as Wave Combinations

## Claim Support Map

| Claim | Label | Source support | Risk |
|---|---|---|---|
| Molecular orbitals can be modeled as linear combinations of atomic orbitals. | model claim | OpenStax; LibreTexts; MIT OCW. | LCAO is an approximation/model, not an exact universal formula. |
| In-phase combinations produce bonding molecular orbitals. | model/teaching claim | OpenStax; MIT OCW. | "Bonding" depends on energy/electron density context. |
| Out-of-phase combinations produce antibonding orbitals with a node between nuclei. | model/teaching claim | OpenStax; LibreTexts; MIT OCW. | Do not overstate node geometry for all orbital types. |
| Molecular orbitals are wavefunctions; probability density is physically interpreted. | theorem/model claim | OpenStax; MIT OCW. | Keep wavefunction sign separate from probability density. |
| Bond order is `(bonding electrons - antibonding electrons) / 2`. | model/bookkeeping claim | OpenStax; LibreTexts. | Introductory formula has scope limits. |
| MO theory can explain O2 paramagnetism at an introductory level. | source claim / deferred example | MIT OCW/OpenStax. | Defer until orbital ordering source custody is stronger. |

## Primary and Teaching Sources

| Source | Source class | Use in paper |
|---|---|---|
| OpenStax Chemistry 2e, "Molecular Orbital Theory," https://openstax.org/books/chemistry-2e/pages/8-4-molecular-orbital-theory | open textbook | LCAO, constructive/destructive interference, bonding/antibonding, bond order. |
| LibreTexts, "Molecular Orbital Theory," https://chem.libretexts.org/Bookshelves/Physical_and_Theoretical_Chemistry_Textbook_Maps/Supplemental_Modules_%28Physical_and_Theoretical_Chemistry%29/Quantum_Mechanics/11%3A_Molecules/Molecular_Orbital_Theory | open textbook | Bonding/antibonding definitions and electron-density language. |
| LibreTexts, "9.3: Molecular Orbital Theory," https://chem.libretexts.org/Bookshelves/Physical_and_Theoretical_Chemistry_Textbook_Maps/Quantum_Chemistry_with_Applications_in_Spectroscopy_%28Fleming%29/09%3A_Molecules/9.03%3A_Molecular_Orbital_Theory | open textbook | Symmetric/antisymmetric combinations and sigma/pi context. |
| MIT OpenCourseWare, "Hybridized & Molecular Orbitals; Paramagnetism," https://ocw.mit.edu/courses/3-091sc-introduction-to-solid-state-chemistry-fall-2010/pages/bonding-and-molecules/10--hybridized-molecular-orbitals-paramagnetism/ | university course notes | LCAO-MO, bonding/antibonding split, sigma/pi and paramagnetism roadmap. |
| MIT OpenCourseWare, 5.111 lecture notes on bonding and antibonding orbitals, https://ocw.mit.edu/courses/5-111-principles-of-chemical-science-fall-2008/ab506dd8d05aaf324e4f287c49da221e_lecnotes14.pdf | university lecture notes PDF | Wavefunction combination, interference term, probability-density framing. |

## Source-Custody Notes

- ROOT-14 may use `psi_A + psi_B` and `psi_A - psi_B` as schematic LCAO forms.
- Normalization constants and overlap integrals are deferred.
- Bonding/antibonding labels require energy and electron-density context.
- O2 paramagnetism is a strong future example, but needs orbital ordering
  source custody before entering the draft body.

## Next Source Tasks

1. Add a technical quantum chemistry source for variational LCAO.
2. Add a worked H2 or H2+ example with normalization conventions.
3. Decide whether ROOT-15 should be MO bond order or O2 paramagnetism.
