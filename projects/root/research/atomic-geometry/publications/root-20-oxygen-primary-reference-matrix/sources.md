# ROOT-20 Source Cluster

## Claim Map

| Claim | Source class | Sources | Boundary |
|---|---|---|---|
| `O2+` needs a reference-chain check before publication. | source-custody finding | AIP/JCP `O2+` complex paper. | Candidate source until exact field and original reference are checked. |
| Neutral `O2` has evaluated-data support. | evaluated data repository | NIST CCCBDB oxygen diatomic page. | Neutral molecule only. |
| Superoxide-context O-O distance should target a KO2 crystal-structure source. | primary-reference target | Abrahams and Kalnajs alpha-potassium superoxide paper. | Solid-state compound context. |
| Peroxide-context O-O distance should target a BaO2 crystal-structure source. | primary-reference target | Single-crystal structural investigation of BaO2. | Solid-state compound context. |

## Sources

| Source | Class | Used for |
|---|---|---|
| Kirrander et al. / JCP via AIP, "Charge-transfer transitions of the O2+-Ar and O2+-N2 complexes," https://pubs.aip.org/aip/jcp/article/159/2/024308/2902103/Charge-transfer-transitions-of-the-O2-Ar-and-O2-N2 | peer-reviewed journal article | `O2+` technical candidate and reference-chain target. |
| NIST CCCBDB, "Experimental data for O2 (Oxygen diatomic)," https://cccbdb.nist.gov/exp2.asp?casno=7782447 | evaluated data repository | Neutral `O2` evaluated-data anchor. |
| Abrahams and Kalnajs, "The Crystal Structure of alpha-Potassium Superoxide," Acta Crystallographica 8, 503-506, DOI:10.1107/S0365110X55001540 | primary crystallography target | Candidate primary source for superoxide-context O-O distance. |
| "Single-crystal structural investigation of BaO2," https://www.sciencedirect.com/science/article/pii/0921453494005621 | peer-reviewed crystallography target | Candidate primary source for peroxide-context O-O distance. |

## Working Inferences

- ROOT should use KO2 and BaO2 as context examples, not as generic free-ion
  replacements.
- The oxygen-family trend should remain a teaching-to-evidence bridge until
  the exact fields are copied into ROOT-18 cards.
- The next useful work is not another broad search; it is exact-field
  extraction for each matrix row.

## Open Checks

1. Record the exact `O2+` field and whether it is experimental, fitted, or
   calculated.
2. Retrieve the alpha-KO2 paper and record the O-O distance field.
3. Retrieve the BaO2 single-crystal paper and record the O-O distance field.
4. Decide whether ROOT may cite abstracts/search snippets before full-paper
   access, or whether rows remain blocked until full text is inspected.
