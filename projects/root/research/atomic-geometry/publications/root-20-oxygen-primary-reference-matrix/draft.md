# Oxygen Primary Reference Matrix

Status: working draft
Paper ID: ROOT-20
Claim stage: source-matrix draft, not publication-ready

## Abstract

ROOT-17 found a useful oxygen-family length trend. ROOT-18 added evidence
cards. ROOT-19 separated gas-phase, neutral, superoxide-context, and
peroxide-context rows.

ROOT-20 turns that into an upgrade matrix. Each row gets a reference target,
context label, blocker, and next action. This is not a new chemistry claim. It
is the checklist ROOT needs before the measured trend can be hardened.

## 1. Upgrade States

ROOT uses five states for molecular measurement rows:

| State | Meaning |
|---|---|
| teaching | useful for explanation, not publication evidence |
| technical candidate | peer-reviewed or technical source found, exact field not checked |
| primary target named | likely primary source named, full field extraction pending |
| evaluated anchor | evaluated database path exists for the row |
| publication-ready | exact value, unit, field, source class, and context are recorded |

No ROOT-17 oxygen-family row is publication-ready yet.

## 2. Reference Matrix

| Row | Better label | Reference target | Upgrade condition | Blocker |
|---|---|---|---|---|
| `O2+` | dioxygen cation / dioxygenyl context | AIP/JCP `O2+` source chain | exact O-O field and source chain recorded | may be calculated or quoted, not original measurement |
| `O2` | neutral oxygen diatomic | NIST CCCBDB experimental data | exact field, value, unit, and citation path recorded | citation format still needs review |
| `O2-` | superoxide-context oxygen pair | alpha-KO2 crystal structure | O-O field recorded from primary crystallography source | solid-state context cannot be relabeled as free ion |
| `O2^2-` | peroxide-context oxygen pair | BaO2 single-crystal structure | O-O field recorded from primary crystallography source | peroxide row may need splitting by compound |

The matrix deliberately keeps `O2-` and `O2^2-` as context rows. That protects
ROOT from using the clean molecular-orbital notation as if it named a single
measurement context.

## 3. What This Changes

ROOT now has a precise next action:

```text
extract exact fields, then upgrade cards
```

That is better than repeating the broad search. It also makes clear that
source titles, search snippets, and teaching tables are not enough for final
evidence.

## 4. What Remains Deferred

ROOT-20 keeps out:

- bond-energy comparison;
- magnetic susceptibility values;
- computed potential-energy curves;
- data scraping or mirrored database output;
- public-release claims.

## 5. Review Notes

Must-fix before publication:

- inspect the full `O2+` source chain;
- inspect the alpha-KO2 primary crystallography source;
- inspect the BaO2 single-crystal source;
- update ROOT-18 evidence cards with exact fields and source classes;
- decide whether peroxide-context must split into multiple compound rows.
