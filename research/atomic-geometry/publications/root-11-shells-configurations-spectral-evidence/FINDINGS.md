# ROOT-11 Findings

## From: configuration/source sweep, 2026-08-30

F-01. ROOT-11 should separate four commonly collapsed words: shell, subshell,
orbital, and electron.

F-02. The capacity sequence follows directly from ROOT-07:

```text
subshell capacity = 2(2l + 1)
s = 2, p = 6, d = 10, f = 14
```

F-03. Electron configurations are notation for occupancy. They are not exact
3D pictures and do not replace wavefunction or spectroscopy source custody.

F-04. Aufbau, Pauli, and Hund are useful first-pass rules, but ROOT must label
them as rules/model guidance with exceptions.

F-05. NIST ASD gives ROOT a real evidence endpoint: energy levels, wavelengths,
transition probabilities, and ground-state/ionization data.

F-06. ROOT should not jump from beautiful periodic-table patterns to symbolic
claims. Periodicity is chemistry/evidence first.

## Blocking Items

- B-01. Resolved for draft stage: add shell/subshell/orbital ladder.
- B-02. Resolved for draft stage: add capacity derivation.
- B-03. Deferred: worked NIST ASD lookup.
- B-04. Deferred: transition-metal exception cases.

## Ready To Draft

ROOT-11 can bridge orbital geometry to chemistry if it treats configurations
as evidence-facing notation rather than as literal orbital pictures.
