# ROOT-20 Findings

F-01. The oxygen-family rows need different source paths:

| Row | Better label | Reference target | Current upgrade state |
|---|---|---|---|
| `O2+` | dioxygen cation / dioxygenyl context | AIP/JCP `O2+` source chain | technical candidate |
| `O2` | neutral oxygen diatomic | NIST CCCBDB experimental data | evaluated anchor |
| `O2-` | superoxide-context oxygen pair | alpha-KO2 primary crystal structure | primary target named |
| `O2^2-` | peroxide-context oxygen pair | BaO2 single-crystal structure | primary target named |

F-02. The matrix upgrades source direction, not publication status. ROOT still
needs exact field checks before changing ROOT-17 from trend draft to
publication evidence.

F-03. `O2-` and `O2^2-` should keep compound-context labels unless ROOT finds
and chooses true gas-phase ion references.

F-04. `O2+` needs reference-chain work because a recent technical source may
quote or calculate constants rather than provide the original experimental
measurement.

F-05. Neutral `O2` remains the least risky row because NIST CCCBDB supplies an
evaluated-data path.

## Boundaries

- B-01. Do not infer exact values from source titles or abstracts.
- B-02. Do not collapse solid-state KO2/BaO2 contexts into free ions.
- B-03. Do not add bond energy or magnetic susceptibility claims.
- B-04. Do not publish any row until exact fields, units, and contexts are
  captured in evidence cards.

## Conclusion

ROOT-20 turns source debt into a concrete upgrade checklist. The next pulse can
work row by row instead of re-searching the same oxygen-family problem.
