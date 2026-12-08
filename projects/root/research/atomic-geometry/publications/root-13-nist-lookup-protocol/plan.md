# Plan: NIST Lookup Protocol

**Module:** atomic-geometry
**Track:** Evidence
**Position:** ROOT-13
**Venue:** ROOT essay series / evidence protocol
**Depends on:** ROOT-11, ROOT-12

---

## Problem

ROOT-11 and ROOT-12 say atomic configuration claims should be checked against
reference data. ROOT-13 makes that instruction operational with a reusable
lookup record.

## Key Claim

Element-specific atomic claims need explicit evidence records: species,
neutral/ion state, ground or excited state, configuration, term/level,
ionization data when relevant, source URL, and access date.

## Methodology

1. Define a lookup record format.
2. Record Cr I and Cu I ground-state evidence.
3. Separate NIST handbook tables, ASD forms, and configuration reference pages.
4. Define when a paper needs a direct lookup versus a secondary teaching
   source.
5. Defer automated ingestion until data terms/schema are reviewed.

## Primary Deliverable

One protocol paper with:

- evidence-card template;
- Cr I and Cu I examples;
- source map;
- workflow figure;
- review gates.

## Stage

`draft-started`

## Source Targets

- NIST Atomic Spectra Database.
- NIST ASD Energy Levels and Lines forms.
- NIST Handbook of Basic Atomic Spectroscopic Data.
- NIST atomic reference configurations.

## Null Fallback

If NIST query behavior changes, ROOT-13 remains a manual evidence protocol
using stable source URLs and access notes.

## Role-Review Gates

- Source Custodian: evidence record completeness.
- Mathematical Custodian: no new configuration theory overclaim.
- Portfolio Boundary Editor: no ingestion tooling without a separate scope.
- Symbolic Boundary Editor: no pattern claims from reference tables.
