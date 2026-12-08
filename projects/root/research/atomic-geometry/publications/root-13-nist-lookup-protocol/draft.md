# NIST Lookup Protocol

Status: working draft
Paper ID: ROOT-13
Claim stage: role-reviewed draft, not publication-ready

## Abstract

ROOT-12 used chromium and copper to show that electron-configuration rules are
models checked against evidence. ROOT-13 defines the evidence workflow. Before
ROOT makes an element-specific atomic claim, it should record a source-backed
evidence card.

The protocol is intentionally modest. It records what was looked up, where it
came from, which fields were used, and what the claim is allowed to say.

## 1. Why a Lookup Protocol Exists

Atomic notation can look cleaner than the evidence behind it. A configuration
such as:

```text
[Ar]3d^10 4s
```

compresses species, ionization state, ground/excited state, shell occupancy,
term notation, measurement history, and reference conventions.

ROOT needs a record format so later papers can distinguish:

- a teaching rule;
- a reference configuration;
- a NIST handbook summary;
- an ASD energy-level query;
- a spectral line or transition claim.

![NIST evidence workflow](figures/nist-evidence-workflow.svg)

## 2. Evidence Card Template

Every element-specific atomic claim should record:

```text
Claim:
Element/species:
Neutral or ion:
Ground/excited:
Configuration / ground shells:
Term or level:
Ionization data:
Source:
Fields used:
Caveats:
```

This is not bureaucracy. It prevents ROOT from treating memorized classroom
configurations as if they were the same thing as evaluated atomic data.

## 3. Chromium Example

ROOT-12 used chromium as the first configuration exception. The draft evidence
card records:

```text
Species: Cr I
State: neutral chromium ground state
Ground shells: 1s^2 2s^2 2p^6 3s^2 3p^6 3d^5 4s
Source: NIST Atomic Data for Chromium handbook table
```

That supports the bounded claim:

```text
NIST handbook data list neutral chromium with ground-state occupancy including
3d^5 4s.
```

It does not by itself explain why chromium has that configuration. Explanation
requires many-electron theory and additional sources.

## 4. Copper Example

ROOT-12 also used copper. The draft evidence card records:

```text
Species: Cu I
State: neutral copper ground state
Ground shells: [Ar]3d^10 4s
Source: NIST ASD ionization-energy query for Cu
```

That supports the bounded claim:

```text
NIST ASD ionization data report neutral copper with ground shells
[Ar]3d^10 4s.
```

Again, this is evidence for occupancy notation. It is not a full derivation of
copper's many-electron ground state.

## 5. Source Types

ROOT should separate NIST source types:

| Source type | ROOT use | Boundary |
|---|---|---|
| handbook table | compact reference facts | not a full workflow record |
| ASD levels form | evaluated energy-level lookup | query settings must be recorded |
| ASD lines form | wavelengths and transitions | line claims need level/transition context |
| reference configuration page | configuration source path | notation conventions must be recorded |

The same element can appear across these sources. ROOT should record which one
is being used for which claim.

## 6. What Not To Infer

An evidence card does not license overclaiming.

Allowed:

```text
NIST source X reports ground shells Y for species Z.
```

Not allowed:

```text
Therefore Aufbau fails because electrons prefer mystical symmetry.
```

Also not allowed:

```text
The configuration order proves filling history.
```

Configuration order is notation. Filling history is a model story and needs a
separate source.

## 7. Automation Boundary

ROOT should not build a scraper yet. First, the repo needs:

- a stable evidence-card schema;
- review of NIST data-use terms and citation requirements;
- a decision about storing query outputs;
- examples from neutral atoms, ions, energy levels, and lines.

Manual evidence cards are enough for the current research phase.

## 8. Source Notes

ROOT-13 rests on:

- NIST Atomic Spectra Database;
- NIST ASD Energy Levels and Lines forms;
- NIST handbook tables for Cr and Cu examples;
- NIST atomic reference configuration pages;
- ROOT-11 and ROOT-12 source standards.

Publication should add archived query output or screenshots only after data-use
policy review.

## 9. Review Notes

Must-fix before publication:

- add a non-exception control example such as neon;
- decide whether evidence cards become Markdown, JSON, or YAML;
- add source citation format;
- review NIST data-use/citation policy before archiving outputs.
