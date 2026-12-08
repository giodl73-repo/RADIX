# ROOT-19 Findings

F-01. The oxygen-family trend is a mixed-context evidence problem, not a single
measurement table.

F-02. `O2+` has the strongest technical-source candidate found in this pass: a
recent JCP/AIP paper reports experimental and calculated constants for
`O2+ (X^2 Pi_g)` including an O-O equilibrium-distance entry near `1.116 A`.

F-03. Neutral `O2` remains the cleanest evaluated-data anchor because NIST
CCCBDB has a dedicated experimental-data page for oxygen diatomic.

F-04. `O2-` is better described as superoxide-context O-O distance until ROOT
adds a primary source for a specific superoxide compound or gas-phase anion
state.

F-05. `O2^2-` must stay peroxide-context, not free gas-phase dianion. Technical
sources commonly discuss peroxide O-O distances through compounds such as
BaO2, MgO2, H2O2, or peroxo complexes.

## Source-Grade Table

| Species label | ROOT-17 value | Better context | Source grade after pass | Publication posture |
|---|---:|---|---|---|
| `O2+` | 112.2 pm | gas-phase dioxygen cation candidate | technical candidate | conditional after exact-field check |
| `O2` | 120.7-121 pm | neutral oxygen diatomic | evaluated-data anchor | conditional |
| `O2-` | 128 pm | superoxide in salts/complexes unless source says otherwise | technical context candidate | draft only |
| `O2^2-` | 149 pm | peroxide O-O pair in compounds | technical context candidate | draft only |

## Boundaries

- B-01. Do not collapse gas-phase ions and solid-state compound contexts.
- B-02. Do not claim `O2^2-` as a free dianion measurement.
- B-03. Do not treat teaching-page values as final measurements.
- B-04. Do not add bond-energy or magnetic-susceptibility values in this pass.

## Conclusion

ROOT-19 strengthens the evidence posture by making mixed context explicit. The
oxygen-family trend remains useful, but publication will require exact source
fields and context-specific citations for every non-neutral row.
