# ROOT-53 Findings

F-01. ROOT-52 established the endpoint-sign scaffold:

```text
p_{L-1}^2 - D q_{L-1}^2 = (-1)^L
```

F-02. If `L` is even, the first-period endpoint has norm `1`, not norm `-1`.

F-03. Endpoint norm `1` alone does not prove the negative branch is empty. A
global nonexistence argument is needed.

F-04. The theorem-direction scaffold is:

```text
L even -> no integer solution to x^2 - D y^2 = -1
```

F-05. The contrapositive form is:

```text
x^2 - D y^2 = -1 has an integer solution -> L odd
```

F-06. ROOT-49's even-period sample rows are:

```text
D = 3, 6, 7, 8, 11, 12, 14, 15, 18, 19, 20, 21, 22, 23, 24, 27, 28, 30
```

F-07. Selected endpoint checks:

```text
D = 3, L = 2, endpoint norm = 1
D = 7, L = 4, endpoint norm = 1
D = 19, L = 6, endpoint norm = 1
```

F-08. ROOT-53 keeps the full proof source-gated. The missing proof must show
that no earlier or later convergent, and no non-convergent integer pair, can
give norm `-1` when the square-root period length is even.

## Boundaries

- B-01. ROOT-53 is a theorem-direction scaffold, not a publication-ready proof.
- B-02. ROOT-53 does not claim endpoint norm `1` by itself proves
  nonexistence.
- B-03. ROOT-53 does not replace modular obstruction checks.
- B-04. ROOT-53 does not assign symbolic meaning to absence, parity, or signs.
- B-05. No biological, medical, fertility, pregnancy, embryology, or
  developmental claim is made.

## Conclusion

ROOT now distinguishes the two halves of the negative Pell parity theorem:
odd period supplies a seed, while even period requires a global nonexistence
argument that remains proof-gated.
