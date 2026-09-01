# ROOT-21 Findings

F-01. ROOT now has three different artifacts that must stay distinct:

| Artifact | Job | Upgrade power |
|---|---|---|
| ROOT-17 trend table | explains the teaching-level length trend | none by itself |
| ROOT-20 reference matrix | names target sources and blockers | can prioritize work |
| ROOT-21 extraction worksheet | records exact fields after inspection | can upgrade cards |

F-02. No oxygen-family row should move to `publication-ready` until the
worksheet records source field, value, unit, method/context, and allowed claim.

F-03. Neutral `O2` is the first extraction target because NIST CCCBDB provides
an evaluated-data page and the row already has the lowest context risk.

F-04. `O2+` remains a technical candidate until ROOT follows the AIP/JCP source
chain and determines whether the O-O field is experimental, fitted, calculated,
or quoted from an older reference.

F-05. Superoxide and peroxide rows remain compound-context rows. Their upgrade
requires primary structural fields from named compounds, not generic ion
labels.

## Boundaries

- B-01. Do not use search snippets as source fields.
- B-02. Do not promote source targets into evidence cards.
- B-03. Do not treat calculated constants, fitted constants, and measured
  structures as interchangeable.
- B-04. Do not add bond energy or magnetic susceptibility to this extraction
  pass.
- B-05. Do not public-release the oxygen-family table until row cards pass.

## Conclusion

ROOT-21 turns exact-field extraction into the gate between source discovery and
publication evidence. The next work can upgrade one row at a time without
weakening the measurement standard.
