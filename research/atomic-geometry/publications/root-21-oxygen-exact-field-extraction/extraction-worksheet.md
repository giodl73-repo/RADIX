# Oxygen Exact-Field Extraction Worksheet

Status: working worksheet

## Extraction States

| State | Meaning |
|---|---|
| target named | source target exists, exact field not inspected |
| field located | source field found, not yet reviewed |
| field copied to card | evidence card updated with field, unit, context, and source class |
| role-reviewed | source custodian and relevant roles reviewed the card |
| publication-ready | card supports a publication claim |

No row in this worksheet starts as publication-ready.

## Required Fields

Each extracted row must record:

- source field name;
- source value;
- source unit;
- converted value, if any;
- conversion note;
- method or source class;
- species and charge context;
- phase/material/compound context;
- electronic or structural state when available;
- allowed claim;
- blocker removed;
- blocker remaining.

## Row Worksheet

| Row | Target | Current state | Field to locate | Context blocker | Next action |
|---|---|---|---|---|---|
| neutral `O2` | NIST CCCBDB oxygen diatomic page | target named | experimental geometry or equivalent O-O distance field | citation format and exact field name | inspect NIST page and update ROOT-18 neutral card |
| `O2+` | AIP/JCP source chain | target named | O-O equilibrium distance or molecular constant field | experimental vs calculated vs quoted lineage | inspect table and references before card update |
| superoxide-context `O2-` | alpha-KO2 crystallography target | target named | O-O distance in alpha-KO2 structure | solid-state compound context | retrieve paper and record exact structural field |
| peroxide-context `O2^2-` | BaO2 single-crystal structural target | target named | O-O distance in BaO2 structure | peroxide row may need compound split | retrieve paper and record exact structural field |

## Upgrade Rule

Only `field copied to card` or later can change ROOT-17 or ROOT-18 measurement
language. `Target named` and `field located` may update source notes, but they
do not upgrade claims.
