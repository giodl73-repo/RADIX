# Negative Pell Reduced-State Return Proof

Status: active proof note
Owner packet: ROOT-70

## Decision

ROOT-70 removes the final internal proof gate left by ROOT-69.

The reduced-state invariant is proved using reduced quadratic surds:

```text
alpha_k > 1
-1 < alpha'_k < 0
```

The continued-fraction shift preserves this condition. In `P,Q` notation it
gives:

```text
0 < sqrt(D) - P_k < Q_k.
```

Therefore, if `Q_k = 1`, then `P_k = a0`, so the state is `(a0,1)`. That state
has partial quotient `2a0`, the closing term of ROOT's full-block period. By
deterministic recurrence and minimality of `L`, every positive return to that
closing state is a multiple of `L`.

Thus:

```text
Q_k = 1 -> L divides k.
```

## Theorem Status

ROOT-65 can now be labeled:

```text
proof-complete theorem packet, peer-reviewed article checked, publication
packaging pending
```

## Remaining Work

Publication packaging remains separate: citation block, attribution note,
reader-facing theorem/proof summary, and any required PROOF validation.

## Boundary

No symbolic, mystical, biological, medical, fertility, pregnancy, embryology,
or developmental claim is made.
