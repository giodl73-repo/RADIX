# ROOT-14 Findings

## From: molecular-orbital source sweep, 2026-08-30

F-01. ROOT-14 should introduce molecular orbitals as combinations of atomic
wavefunctions, not as overlapping hard shapes.

F-02. The simplest safe model is:

```text
bonding: psi_A + psi_B
antibonding: psi_A - psi_B
```

with normalization and overlap constants deferred.

F-03. Constructive and destructive language is useful, but ROOT should connect
it to probability density between nuclei and nodal structure rather than sound
wave intuition alone.

F-04. The antibonding orbital is the first molecular place where a node between
nuclei matters directly. That keeps the atomic-node sequence alive.

F-05. Bond order is useful bookkeeping, but it is not a full bond-energy
calculation.

F-06. O2 paramagnetism is a good future demonstration, but ROOT should not use
it until orbital ordering and unpaired-electron source custody are in place.

## Blocking Items

- B-01. Resolved for draft stage: add LCAO bonding/antibonding diagram.
- B-02. Resolved for draft stage: add bond-order formula.
- B-03. Deferred: normalized H2/H2+ derivation.
- B-04. Deferred: O2 paramagnetism case.

## Ready To Draft

ROOT-14 can bridge atomic and molecular form if it keeps LCAO as model language
and keeps exact computation out of the first essay.
