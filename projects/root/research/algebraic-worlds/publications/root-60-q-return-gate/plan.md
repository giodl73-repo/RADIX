# ROOT-60 Plan: Q-Return Gate

Status: draft-started
Claim stage: proof-route note

## Key Question

What exact lemma remains after ROOT-59 proves negative Pell solutions are
continued-fraction convergents?

## Working Claim

A negative-norm convergent forces `Q_(n+1) = 1` and `n + 1` odd. Therefore the
remaining endpoint-placement gate is the return-divisibility lemma
`Q_k = 1 -> L divides k`.

## Method

1. Start from the complete-quotient norm identity.
2. Compare a norm `-1` convergent with that identity.
3. Extract `Q_(n+1) = 1` and oddness of `n + 1`.
4. State the remaining return-divisibility lemma.
5. Show how that lemma would close the reverse direction.

## Deliverable

A proof-route note, draft, findings file, sources file, figure plan, role
review, and SVG diagram for the Q-return gate.

## Role Gates

- Mathematical Custodian: verify sign and index arithmetic.
- Source Steward: keep the return-divisibility lemma source-gated.
- Boundary Keeper: prevent Q-return reduction from becoming theorem closure.
- Visual Editor: show the narrowed endpoint gate.

## Cross-Paper Interfaces

- Uses ROOT-56's norm identity.
- Uses ROOT-59's convergent-gate proof.
- Narrows ROOT-58's endpoint gate.
