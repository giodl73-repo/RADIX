# Plan: Molecular Orbitals as Wave Combinations

**Module:** atomic-geometry
**Track:** Molecular Form
**Position:** ROOT-14
**Venue:** ROOT essay series / molecular-geometry explainer
**Depends on:** ROOT-07, ROOT-08, ROOT-11

---

## Problem

ROOT has described atomic orbitals as probability geometry. Molecular orbital
theory asks what happens when atomic wavefunctions are combined across more
than one nucleus. ROOT-14 introduces that bridge without turning simple LCAO
diagrams into exact molecules.

## Key Claim

In molecular orbital theory, molecular orbitals can be approximated as linear
combinations of atomic orbitals. In-phase combinations increase electron
density between nuclei and form bonding orbitals; out-of-phase combinations
introduce a node between nuclei and form antibonding orbitals.

## Methodology

1. Define LCAO as model language.
2. Show two `1s` atomic orbitals combining in phase and out of phase.
3. Connect constructive/destructive wave combination to bonding/antibonding.
4. Define bond order as `(bonding electrons - antibonding electrons) / 2`.
5. Defer full computational chemistry and real molecule data.

## Primary Deliverable

One molecular-orbital bridge paper with:

- LCAO equation;
- bonding/antibonding diagram;
- bond-order formula;
- source map;
- warning against exactness overclaims.

## Stage

`draft-started`

## Source Targets

- OpenStax Chemistry 2e molecular orbital theory.
- LibreTexts molecular orbital theory.
- MIT OCW chemistry lecture notes on molecular orbitals.
- Later: quantum chemistry source for variational LCAO derivation.

## Null Fallback

If molecular examples become too complex, ROOT-14 remains a hydrogen molecule
ion / hydrogen molecule bridge and defers larger molecules.

## Role-Review Gates

- Mathematical Custodian: LCAO and bond-order formulas.
- Geometric Builder: bonding/antibonding nodal diagram.
- Source Custodian: teaching vs technical source classes.
- Symbolic Boundary Editor: no molecule mysticism.
- Portfolio Boundary Editor: no computational chemistry tooling yet.
