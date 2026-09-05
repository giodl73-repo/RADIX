# ROOT-70 Findings

F-01. The reduced-state invariant can be proved internally by treating complete
quotients as reduced quadratic surds with:

```text
alpha_k > 1
-1 < alpha'_k < 0
```

F-02. The first post-integer complete quotient `alpha_1 = 1/(sqrt(D)-a0)` is
reduced because `0 < sqrt(D) - a0 < 1`.

F-03. Reducedness is stable under the continued-fraction shift
`alpha -> 1/(alpha - floor(alpha))`.

F-04. In `P,Q` notation, reducedness gives:

```text
0 < sqrt(D) - P_k < Q_k.
```

F-05. If `Q_k = 1`, then `0 < sqrt(D) - P_k < 1`, so `P_k = a0` and
`(P_k,Q_k) = (a0,1)`.

F-06. Since `(a0,1)` has partial quotient `2a0`, it is the closing state in
ROOT's full-block convention. By deterministic recurrence and minimality of
`L`, all positive returns to that state occur at multiples of `L`.

F-07. Therefore `Q_k = 1 -> L divides k`, removing the final conditional gate
left by ROOT-69.

F-08. ROOT-65 can now become proof-complete, with publication packaging and
attribution still pending.

## Remaining Work

- R-01. Update the publication-facing theorem packet with the completed proof
  ladder.
- R-02. Add citation and attribution text.
- R-03. Decide whether PROOF validation is required for the final packaged
  artifact.
- R-04. No symbolic, mystical, biological, medical, fertility, pregnancy,
  embryology, or developmental claim is made.
