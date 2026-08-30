# ROOT-12 Source Cluster

Paper: `root-12-configuration-exceptions-evidence`
Title: Configuration Exceptions as Evidence

## Claim Support Map

| Claim | Label | Source support | Risk |
|---|---|---|---|
| Aufbau filling predicts a standard order but has exceptions. | rule/model claim | OpenStax Chemistry 2e. | Do not imply Aufbau is useless. |
| Chromium ground configuration is commonly given as `[Ar] 3d^5 4s^1`. | reference claim | NIST atomic reference data; OpenStax exception discussion. | Confirm notation order and source convention. |
| Copper ground configuration is commonly given as `[Ar] 3d^10 4s^1`. | reference claim | NIST atomic reference data; OpenStax exception discussion. | Confirm neutral atom state and notation order. |
| Half-filled/full-filled subshell stability is a useful teaching shorthand. | interpretation / model | OpenStax and chemistry teaching sources. | Shorthand is not a full many-electron derivation. |
| Exception behavior reflects energy balance in many-electron atoms. | model claim | NIST/OpenStax; later quantum chemistry source. | Exchange/configuration interaction need stronger sources. |
| Evaluated data should anchor element-specific atomic claims. | source-standard claim | NIST ASD and compendium. | ASD interpretation requires care. |

## Primary and Reference Sources

| Source | Source class | Use in paper |
|---|---|---|
| NIST, "Atomic Reference Data for Electronic Structure Calculations, Electronic Configurations of the Elements," https://www.nist.gov/pml/atomic-reference-data-electronic-structure-calculations/atomic-reference-data-electronic-8 | standards/reference | Reference configurations for elements including Cr and Cu. |
| NIST, "Atomic States, Shells, and Configurations," https://www.nist.gov/pml/atomic-spectroscopy-compendium-basic-ideas-notation-data-and-formulas/atomic-spectroscopy-10 | standards/reference | Configuration notation and shell/subshell vocabulary. |
| NIST Atomic Spectra Database, https://www.nist.gov/pml/atomic-spectra-database | evaluated database | Evidence layer for atomic levels and transitions. |
| OpenStax Chemistry 2e, "Electronic Structure of Atoms (Electron Configurations)," https://openstax.org/books/chemistry-2e/pages/6-4-electronic-structure-of-atoms-electron-configurations | open textbook | Filling rules and exception discussion. |
| OpenStax Chemistry 2e, Chapter 6 Summary, https://openstax.org/books/chemistry-2e/pages/6-summary | open textbook summary | Concise Pauli/Hund/Aufbau wording. |

## Source-Custody Notes

- State whether configuration is neutral atom, ion, ground state, or excited
  state.
- Configuration order may be written as `[Ar] 3d^5 4s^1` or `[Ar] 4s^1 3d^5`
  depending on convention. ROOT should not confuse notation order with filling
  history.
- Avoid saying an electron "jumps" unless explicitly marked as teaching
  shorthand.
- Future technical work needs a quantum chemistry source for exchange energy
  and configuration interaction.

## Next Source Tasks

1. Add direct NIST screenshots or query notes for Cr and Cu.
2. Add a stronger source on exchange stabilization.
3. Decide whether ROOT-13 should be NIST ASD workflow or molecular orbitals.
