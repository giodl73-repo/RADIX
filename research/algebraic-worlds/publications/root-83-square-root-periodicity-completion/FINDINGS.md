# ROOT-83 Findings

Status: proof completion complete

## Findings

F-01. ROOT-43's open gap was the finite-state bound for `Q_k`.

F-02. ROOT-70's reduced-state invariant supplies the missing bound:

```text
-sqrt(D) < P_k < sqrt(D)
0 < Q_k < 2 sqrt(D)
```

F-03. Those two inequalities give a finite set of integer states for fixed
`D`.

F-04. Since nonsquare integer square roots are irrational, the continued
fraction cannot terminate.

F-05. Infinite nonterminating motion through a finite deterministic state
space forces eventual periodicity.

## Decision

Promote the square-root forward periodicity theorem from scaffold to internal
proof-complete status. Keep the full Lagrange `iff` theorem source-gated.
