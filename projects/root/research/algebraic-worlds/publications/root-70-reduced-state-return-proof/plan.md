# ROOT-70 Plan: Reduced-State Return Proof

Status: draft-started

## Question

Can ROOT remove the last conditional step in the negative Pell proof by proving
the reduced-state invariant and `Q_k = 1` return-divisibility internally?

## Target

Prove, for square-root complete quotients in ROOT notation:

```text
Q_k = 1 -> L divides k
```

where `L` is the full repeated-block period.

## Method

1. State reduced complete quotients as reduced quadratic surds.
2. Prove the reduced condition is preserved by the continued-fraction shift.
3. Show that `Q_k = 1` forces `P_k = a0`.
4. Identify `(P_k,Q_k) = (a0,1)` as the period-return state.
5. Use deterministic recurrence and minimality of `L` to prove divisibility.

## Null Result

If the reduced-state proof cannot be made self-contained, keep ROOT-65 as a
release candidate and keep the return-divisibility gate open.

## Roles

- Mathematical Custodian: check the reduced-surd invariant and divisibility
  logic.
- Source Custodian: keep external sources as checks, not proof substitutes.
- Biological Caution Editor: confirm no biological analogy appears.
- Symbolic Boundary Editor: confirm no symbolic reading appears.
