# ROOT-18 Source Cluster

## Claim Map

| Claim | Source class | Sources | Boundary |
|---|---|---|---|
| ROOT needs source classes for molecular measured claims. | methodology inference | ROOT-13; ROOT-17 role review. | Internal workflow claim, not external chemistry fact. |
| NIST CCCBDB can anchor neutral molecule experimental data. | evaluated data repository | NIST CCCBDB experimental data pages. | Use cited fields; do not imply all ions are covered. |
| LibreTexts can support teaching-level MO trends. | open educational text | LibreTexts oxygen MO page. | Draft and teaching support, not final measurement authority for ion data. |
| Charged oxygen species require context-aware sources. | source-custody inference | ROOT-17 open checks; chemistry source practice. | Publication blocker until technical sources are added. |

## Sources

| Source | Class | Used for |
|---|---|---|
| NIST CCCBDB, "Experimental data for O2 (Oxygen diatomic)," https://cccbdb.nist.gov/exp2.asp?casno=7782447 | evaluated data repository | Neutral `O2` measurement anchor and example evidence-card source. |
| NIST Chemistry WebBook, https://webbook.nist.gov/chemistry/ | evaluated data repository | Future thermochemistry, spectra, and identifier cross-checks. |
| LibreTexts, "Molecular Orbital Theory Predicts that Molecular Oxygen is Paramagnetic," https://chem.libretexts.org/Courses/Pacific_Union_College/Quantum_Chemistry/09:_Chemical_Bonding_in_Diatomic_Molecules/9.10:_Molecular_Orbital_Theory_Predicts_that_Molecular_Oxygen_is_Paramagnetic | open educational text | Teaching-level oxygen-family bond-order and length trend. |

## Working Inferences

- A measurement-card workflow is the right next layer because ROOT now has both
  model counts and source-cited measured values.
- Ion and peroxide values should be separated from neutral `O2` because source
  availability and chemical context differ.
- ROOT should prefer small manually curated evidence records before any
  automation.

## Open Checks

1. Review NIST citation and data-use guidance before archiving query output.
2. Find technical ion-specific sources for `O2+`, `O2-`, and peroxide O-O
   distances.
3. Decide whether evidence cards should later be Markdown, YAML, or JSON.
