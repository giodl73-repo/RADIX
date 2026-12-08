# ROOT-56 Findings

F-01. The proof naturally splits into two different tasks:

```text
odd period -> negative Pell seed
negative Pell solution -> odd period
```

F-02. The first task has a short derivation once the complete-quotient return
`Q_L = 1` is established in ROOT's indexing.

F-03. The derivation uses the identity:

```text
A_n^2 - D B_n^2 = (-1)^(n+1) Q_(n+1)
```

with `n = L - 1`.

F-04. The endpoint identity becomes:

```text
A_(L-1)^2 - D B_(L-1)^2 = (-1)^L
```

because the period return gives `Q_L = 1`.

F-05. Therefore odd period supplies a negative Pell seed:

```text
L odd -> A_(L-1)^2 - D B_(L-1)^2 = -1
```

F-06. The reverse direction is the remaining theorem-pressure point. It must
show that an arbitrary negative Pell solution forces odd continued-fraction
period.

F-07. Ikenaga states the parity theorem directly. Gawron and Kobos use the same
equivalence and cite Stark's `An Introduction to Number Theory`, Theorem 7.26.

F-08. ROOT should not treat the reverse direction as internally proved until a
future packet either checks Stark or writes a complete proof from least units
and continued fractions.

## Boundaries

- B-01. ROOT-56 is a proof ledger, not a finished proof.
- B-02. The endpoint direction depends on the `Q_L = 1` period-return gate.
- B-03. The reverse direction remains source-gated.
- B-04. No symbolic, mystical, biological, medical, fertility, pregnancy,
  embryology, or developmental claim is made.

## Conclusion

ROOT has learned where the theorem actually bites: endpoint signs are a local
complete-quotient calculation, while nonexistence for even period requires the
global reverse theorem.
