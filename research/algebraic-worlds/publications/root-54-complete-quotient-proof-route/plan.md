# ROOT-54 Plan: Complete-Quotient Proof Route

Status: draft-started
Claim stage: proof-route scaffold

## Key Question

What lemma chain is needed to turn ROOT-48's negative Pell period-parity
criterion into a publication-ready proof?

## Working Claim

The proof route should pass through complete quotients, reduced-state return,
period symmetry, convergent endpoint identities, and the contrapositive that a
norm `-1` solution forces odd period.

## Method

1. Name the complete quotient state.
2. Record the recurrence already used by ROOT-43 and ROOT-50.
3. List the lemmas needed for period endpoint sign.
4. List the lemmas needed for even-period nonexistence.
5. Mark each lemma as proved, internally scaffolded, or source debt.

## Deliverable

A draft proof-route scaffold, findings file, source ledger, role review, figure
plan, and SVG showing the route from complete quotients to the parity theorem.

## Role Gates

- Mathematical Custodian: verify lemma dependency order.
- Source Steward: keep unproved lemmas source-gated.
- Visual Editor: make the proof-route dependency graph readable.
- Boundary Keeper: prevent proof-route status from being overstated.

## Cross-Paper Interfaces

- Extends ROOT-43 complete quotient periodicity.
- Uses ROOT-51 convergent recurrence and norm bridge.
- Uses ROOT-52 endpoint sign and ROOT-53 nonexistence scaffolds.
- Targets ROOT-48's full period-parity theorem.
