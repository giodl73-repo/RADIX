# Oxygen Family Measured Trend

Status: working draft
Paper ID: ROOT-17
Claim stage: source-gated draft, not publication-ready

## Abstract

ROOT-16 made a qualitative prediction from molecular-orbital occupancy:
changing the number of antibonding pi-star electrons changes bond order and
magnetic pairing.

ROOT-17 asks for a measured check. In the oxygen family, the predicted
bond-order sequence is:

```text
O2+   O2   O2-   O2^2-
2.5   2    1.5   1
```

The measured bond-length trend runs in the opposite direction:

```text
shorter O-O distance -> stronger/higher bond order
longer O-O distance  -> weaker/lower bond order
```

This does not make bond order a ruler. It makes bond order a model statistic
that correctly orders a controlled trend.

## 1. From Count to Measurement

ROOT-15 counted bonding and antibonding electrons. ROOT-16 applied that count
to the oxygen family. The measured-evidence question is narrower:

```text
Does the count order the O-O distances correctly?
```

The teaching-level answer is yes. Higher bond order corresponds to shorter
reported O-O distance across `O2+`, `O2`, `O2-`, and `O2^2-`.

## 2. The Trend Table

![Oxygen family measured trend](figures/oxygen-family-measured-trend.svg)

| Species | Bond order | Teaching-level O-O length, pm | Evidence status |
|---|---:|---:|---|
| `O2+` | 2.5 | 112.2 | needs technical confirmation |
| `O2` | 2 | 120.7-121 | NIST/evaluated-data anchor available |
| `O2-` | 1.5 | 128 | needs technical confirmation |
| `O2^2-` | 1 | 149 | needs context check |

The ordering is the claim:

```text
O2+ < O2 < O2- < O2^2-
```

ROOT should treat the numbers as source-cited teaching values until a
publication pass checks technical spectroscopy or computational-chemistry
sources.

## 3. Why This Is a Better Evidence Bridge

The oxygen-family case links three layers:

```text
MO occupancy -> bond-order arithmetic -> measured length trend
```

That is deeper than saying that orbitals have shapes. The shapes and nodes
matter because they define molecular-orbital slots; the slots define occupancy;
the occupancy changes the count; the count predicts a real trend.

## 4. What ROOT Must Not Overclaim

Bond order is not a direct measurement formula:

```text
bond length != constant / bond order
```

It is also not a complete energy model. Bond energy and bond length often move
together in related families, but dissociation values depend on definitions,
state, charge, environment, and source convention.

ROOT-17 therefore says:

```text
The oxygen-family bond-order model correctly orders a cited bond-length trend.
```

It does not say:

```text
Bond order exactly determines bond length or bond energy.
```

## 5. Source Notes

LibreTexts gives the teaching-level oxygen-family trend and reports the
increasing bond-length order with representative values. NIST CCCBDB gives
evaluated-data context for neutral `O2`.

Publication requires a stronger technical source for the ion values, especially
`O2^2-`, where peroxide chemistry may be compound-context rather than a simple
free diatomic dianion measurement.

## 6. Review Notes

Must-fix before publication:

- add technical ion-specific bond-length sources;
- state the measurement context for `O2^2-`;
- decide whether bond energies belong in this paper or a separate appendix;
- keep magnetic susceptibility quantitative claims deferred.
