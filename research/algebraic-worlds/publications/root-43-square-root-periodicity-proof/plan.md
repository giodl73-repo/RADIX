# ROOT-43 Plan: Square-Root Periodicity Proof

Status: draft-started
Claim stage: forward-proof draft

## Key Question

Can ROOT prove the forward direction needed by its square-root continued
fraction examples?

## Working Claim

For nonsquare positive integer `D`, the continued fraction for `sqrt(D)` is
eventually periodic. The proof tracks complete quotients of the form:

```text
(sqrt(D) + P) / Q
```

where integer pairs `(P, Q)` recur from a finite set.

## Method

1. Define the complete-quotient state for `sqrt(D)`.
2. Record the recurrence for `P`, `Q`, and the next partial quotient.
3. State the bounded-state obligation.
4. Use finite recurrence plus irrational nontermination to conclude eventual
   repetition.
5. Keep publication proof polish and external references visible.

## Deliverable

A draft proof appendix, findings file, source ledger, role review, figure plan,
and SVG showing finite complete-quotient states returning to a previous state.

## Role Gates

- Mathematical Custodian: verify recurrence and proof obligations.
- Source Steward: keep Lagrange theorem references as publication debt.
- Visual Editor: show finite state recurrence clearly.
- Boundary Keeper: block overclaiming the full iff theorem.

## Cross-Paper Interfaces

- Strengthens ROOT-42's forward-direction scaffold.
- Explains why ROOT-38 through ROOT-41 square-root examples repeat.
- Leaves the reverse direction source-gated.
