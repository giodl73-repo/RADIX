# ROOT-61 Plan: Q-Return Divisibility

Status: draft-started
Claim stage: conditional proof note

## Key Question

Can ROOT prove the remaining endpoint-placement gate:

```text
Q_k = 1 -> L divides k
```

under the standard reduced complete-quotient invariant?

## Working Claim

Yes. If `Q_k = 1`, the reduced-state inequality
`0 < sqrt(D) - P_k < Q_k` forces `P_k = a0`, so the state is exactly the
period-return state. Minimality and determinism then imply `L divides k`.

## Method

1. State the reduced complete-quotient invariant.
2. Use `Q_k = 1` to force `P_k = a0`.
3. Identify `(P_k, Q_k)` as the period-return state.
4. Use minimality of `L` and deterministic recurrence to get divisibility.
5. Compose the result with ROOT-59 and ROOT-60.

## Deliverable

A proof note, draft, findings file, sources file, figure plan, role review, and
SVG diagram closing the Q-return divisibility gate conditionally.

## Role Gates

- Mathematical Custodian: verify reduced-state and divisibility logic.
- Source Steward: keep the reduced-state invariant source-gated.
- Boundary Keeper: prevent conditional proof status from becoming final
  publication status.
- Visual Editor: show the gate closure and remaining source custody.

## Cross-Paper Interfaces

- Closes the gate named in ROOT-60.
- Uses ROOT-59 and ROOT-60 to assemble the reverse direction.
- Points back to ROOT-56 source custody for complete-quotient identities.
