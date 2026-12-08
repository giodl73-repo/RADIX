# ROOT-19 Source Cluster

## Claim Map

| Claim | Source class | Sources | Boundary |
|---|---|---|---|
| `O2+` has technical spectroscopy/data-table candidates near the ROOT-17 length value. | peer-reviewed journal article | JCP/AIP charge-transfer transitions paper. | Candidate until exact field and reference chain are checked. |
| Neutral `O2` has evaluated experimental molecular data. | evaluated data repository | NIST CCCBDB oxygen diatomic experimental-data page. | Neutral molecule only. |
| Superoxide and peroxide O-O distances are often reported in compound contexts. | peer-reviewed / technical source | PRB FeO2 spin-transition paper; Scientific Reports aluminum-oxide paper; inorganic chemistry references cited by them. | Context values, not free-ion general values. |
| The oxygen-family bond-length trend remains teaching-supported. | open educational text | LibreTexts oxygen MO page. | Teaching trend, not final measurement authority. |

## Sources

| Source | Class | Used for |
|---|---|---|
| Kirrander et al. / JCP via AIP, "Charge-transfer transitions of the O2+-Ar and O2+-N2 complexes," https://pubs.aip.org/aip/jcp/article/159/2/024308/2902103/Charge-transfer-transitions-of-the-O2-Ar-and-O2-N2 | peer-reviewed journal article | Technical candidate for `O2+` molecular constants and O-O distance context. |
| NIST CCCBDB, "Experimental data for O2 (Oxygen diatomic)," https://cccbdb.nist.gov/exp2.asp?casno=7782447 | evaluated data repository | Neutral `O2` experimental-data anchor. |
| Scientific Reports, "Prediction of new thermodynamically stable aluminum oxides," https://www.nature.com/articles/srep09518 | peer-reviewed journal article | Technical-context statement that normal-condition O-O lengths are about `1.21 A` in `O2`, `1.28 A` in superoxide, and `1.47 A` in peroxide. |
| Physical Review B, "Electronic spin transition in FeO2: Evidence for Fe(II) with peroxide O2 dimer," https://link.aps.org/accepted/10.1103/PhysRevB.100.014418 | peer-reviewed journal article | Context warning that superoxide/peroxide length examples are tied to compounds such as KO2 and BaO2. |
| LibreTexts, "Molecular Orbital Theory Predicts that Molecular Oxygen is Paramagnetic," https://chem.libretexts.org/Courses/Pacific_Union_College/Quantum_Chemistry/09:_Chemical_Bonding_in_Diatomic_Molecules/9.10:_Molecular_Orbital_Theory_Predicts_that_Molecular_Oxygen_is_Paramagnetic | open educational text | Teaching-level oxygen-family trend retained for draft continuity. |

## Working Inferences

- `O2+` may be upgraded first, but only after ROOT records which table field
  supports the exact value and whether it is experimental or calculated.
- `O2-` and `O2^2-` should be renamed in publication tables as
  superoxide-context and peroxide-context rows unless true gas-phase ion data
  are found.
- ROOT-17 should remain a trend paper rather than an exact measured-data table.

## Open Checks

1. Follow the JCP/AIP references for `O2+` constants back to the original
   experimental source.
2. Find primary crystal-structure references for KO2 and BaO2.
3. Decide whether ROOT should split `O2^2-` into hydrogen peroxide, alkaline
   peroxide salts, and peroxo complexes.
