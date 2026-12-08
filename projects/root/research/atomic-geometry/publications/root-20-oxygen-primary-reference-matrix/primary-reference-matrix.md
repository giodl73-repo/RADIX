# Oxygen Primary Reference Matrix

Status: working source-custody matrix

| Row | Model label | Measurement context | Target source | Current state | Upgrade condition |
|---|---|---|---|---|---|
| `O2+` | dioxygen cation | gas-phase cation or dioxygenyl complex context | AIP/JCP `O2+` source chain | technical candidate | exact O-O field, method, and reference chain recorded |
| `O2` | neutral dioxygen | neutral oxygen diatomic | NIST CCCBDB experimental data | evaluated anchor | exact field and citation path recorded |
| `O2-` | superoxide | alpha-KO2 or other named superoxide compound | Acta Crystallographica alpha-KO2 paper | primary target named | primary O-O field and compound context recorded |
| `O2^2-` | peroxide | BaO2 or other named peroxide compound | BaO2 single-crystal structural paper | primary target named | primary O-O field and compound context recorded |

## Upgrade Checklist

- Do not upgrade from `technical candidate` until the exact value field is
  inspected.
- Do not use search snippets as publication evidence.
- Do not relabel KO2 or BaO2 values as free-ion values.
- Do not combine length, bond energy, and magnetic susceptibility in one card.
- Do not publish until ROOT-18 starter cards contain the source field, unit,
  context, and allowed claim.

## Next Extraction Order

1. Neutral `O2`: easiest evaluated-data card.
2. `O2+`: highest payoff technical cation row.
3. Alpha-KO2: superoxide-context row.
4. BaO2: peroxide-context row.
