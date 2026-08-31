# ROOT-18 Findings

F-01. Molecular measurements need more context than the introductory ROOT-17
trend table shows.

F-02. ROOT should distinguish at least four classes:

| Class | Example | Publication posture |
|---|---|---|
| model quantity | bond order `2`, unpaired count `2` | may be derived from a specified MO diagram |
| teaching value | `O2+` length from an educational page | private draft only until technical source check |
| evaluated datum | neutral `O2` value from NIST CCCBDB | usable with citation and field context |
| context-bound datum | peroxide O-O distance in a compound | cannot be generalized to free `O2^2-` without care |

F-03. A molecular evidence card should record the allowed claim in plain
language. This prevents a value from silently changing meaning between draft,
figure, and sales packet.

F-04. ROOT should not scrape or mirror large database outputs yet. Manual cards
are enough until citation and data-use policy are reviewed.

F-05. The oxygen family should remain a trend bridge until each ion value has a
technical source and context field.

## Boundaries

- B-01. No value enters a publication table without species, property, unit,
  source class, and retrieval path.
- B-02. No compound-context peroxide value is treated as a free dianion
  measurement.
- B-03. No bond energy, enthalpy, dissociation energy, or magnetic
  susceptibility comparison is mixed into a length table without definitions.
- B-04. No biological, symbolic, or mystical interpretation is attached to
  oxygen measurements.

## Conclusion

ROOT-18 turns measured chemistry from a loose citation problem into an
evidence-card workflow. That lets ROOT keep the wonder of count meeting
measurement while protecting the repo from context drift.
