# Molecular Measurement Evidence Cards

Status: working draft
Paper ID: ROOT-18
Claim stage: methodology draft, not publication-ready

## Abstract

ROOT-17 connected molecular-orbital bond order to a measured oxygen-family
bond-length trend. That is useful, but it creates a new failure mode: the repo
can start treating chemistry values as free-floating facts.

ROOT-18 adds a control layer. Before a molecular measurement supports a ROOT
publication, it needs an evidence card.

The card records the species, charge, property, value, unit, state, source
class, retrieval path, and allowed claim. If those fields are unknown, the
measurement can stay in a private draft but cannot become a publication fact.

## 1. Why Measurements Need Cards

The bond-order model is arithmetic inside a diagram:

```text
bond order = (bonding electrons - antibonding electrons) / 2
```

Measured chemistry is not arithmetic in the same way. A reported O-O distance
may depend on species, charge, phase, electronic state, vibrational averaging,
compound context, and source convention.

That means ROOT has to keep two statements separate:

```text
The model gives O2 bond order 2.
```

and:

```text
A source reports an O-O bond length for a specific oxygen species in a specific context.
```

## 2. The Evidence Card

ROOT-18 introduces a reusable template:

[`evidence-card-template.md`](evidence-card-template.md)

The most important field is `Allowed claim`. It forces the writer to say what
the value can actually support.

Example:

```text
Allowed claim: neutral O2 is the evaluated-data anchor for the ROOT-17 length trend
Not allowed: this card does not validate all oxygen ion lengths
```

That distinction matters because a value can look precise while its context is
still unresolved.

## 3. Oxygen-Family Starter Cards

ROOT-18 adds starter cards for:

- neutral `O2`;
- `O2+`;
- `O2-`;
- `O2^2-` / peroxide-context O-O distance.

The cards are stored in:

[`oxygen-family-starter-cards.md`](oxygen-family-starter-cards.md)

Only neutral `O2` has a NIST evaluated-data anchor in this first pass. The ion
and peroxide-context values remain teaching-source draft values until a
technical source pass confirms their measurement context.

## 4. What This Changes

ROOT can now say:

```text
This trend is promising, but only this row is publication-anchored.
```

That is stronger than either false confidence or paralysis. It lets the repo
keep building while making source debt visible.

## 5. What Comes Next

The next measured-data appendix should fill the missing technical-source fields
for `O2+`, `O2-`, and peroxide-context O-O distances. Bond energies should wait
until ROOT decides whether it is comparing bond enthalpy, dissociation energy,
computed well depth, or another property.

## 6. Review Notes

Must-fix before publication:

- review NIST citation and data-use requirements;
- add technical ion-specific sources;
- choose Markdown, YAML, or JSON for durable evidence-card storage;
- decide whether screenshots or archived query outputs are allowed.
