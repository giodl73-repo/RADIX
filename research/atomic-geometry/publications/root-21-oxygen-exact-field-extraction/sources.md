# ROOT-21 Source Cluster

## Claim Map

| Claim | Source class | Sources | Boundary |
|---|---|---|---|
| Source targets are not equivalent to extracted evidence fields. | methodology finding | ROOT-18; ROOT-20. | Internal source-custody rule. |
| Neutral `O2` should be the first exact-field extraction target. | evaluated-data workflow | NIST CCCBDB oxygen diatomic page. | Neutral molecule only. |
| `O2+` source-chain inspection must separate experimental, fitted, calculated, and quoted values. | source-custody finding | AIP/JCP `O2+` paper. | Candidate until field lineage is checked. |
| Superoxide/peroxide rows need compound-context primary fields. | source-custody finding | ROOT-20 KO2/BaO2 targets. | Do not generalize to free ions. |

## Sources

| Source | Class | Used for |
|---|---|---|
| NIST CCCBDB, "Experimental data for O2 (Oxygen diatomic)," https://cccbdb.nist.gov/exp2.asp?casno=7782447 | evaluated data repository | First exact-field extraction target for neutral `O2`. |
| Kirrander et al. / JCP via AIP, "Charge-transfer transitions of the O2+-Ar and O2+-N2 complexes," https://pubs.aip.org/aip/jcp/article/159/2/024308/2902103/Charge-transfer-transitions-of-the-O2-Ar-and-O2-N2 | peer-reviewed journal article | `O2+` source-chain target. |
| Abrahams and Kalnajs, "The Crystal Structure of alpha-Potassium Superoxide," Acta Crystallographica 8, 503-506, DOI:10.1107/S0365110X55001540 | primary crystallography target | Superoxide-context exact-field target. |
| "Single-crystal structural investigation of BaO2," https://www.sciencedirect.com/science/article/pii/0921453494005621 | peer-reviewed crystallography target | Peroxide-context exact-field target. |

## Working Inferences

- ROOT should upgrade rows in order of context clarity, not narrative appeal.
- The neutral `O2` row can likely become the first checked evidence card after
  exact NIST field extraction.
- Charged and compound-context rows need field extraction plus context wording.

## Open Checks

1. Extract the exact neutral `O2` field from NIST CCCBDB.
2. Follow the `O2+` source chain to original constants.
3. Retrieve alpha-KO2 and BaO2 full source fields.
4. Decide whether ROOT evidence cards should store a quote-free paraphrase or
   a short compliant source excerpt.
