# ROOT-48 Findings

F-01. Let `L` be the period length of the simple continued fraction for
`sqrt(D)`, with `D` a nonsquare positive integer.

F-02. The theorem scaffold is:

```text
x^2 - D y^2 = -1 is solvable iff L is odd
```

F-03. If `L` is odd, the convergent ending one period gives a norm `-1`
solution.

F-04. If `L` is even, the negative Pell branch has no integer solution.

F-05. Sample live rows:

```text
D = 2: period length 1, 1^2 - 2(1^2) = -1
D = 5: period length 1, 2^2 - 5(1^2) = -1
D = 13: period length 5, 18^2 - 13(5^2) = -1
```

F-06. Sample blocked rows:

```text
D = 3: period length 2, no negative Pell solution
D = 7: period length 4, no negative Pell solution
```

F-07. The parity criterion explains why ROOT-47's modular obstruction rows fit
the broader continued-fraction pattern.

F-08. ROOT-48 does not yet prove the full convergent-norm identity required for
publication.

## Boundaries

- B-01. ROOT-48 states a theorem scaffold, not a publication-ready theorem.
- B-02. ROOT-48 does not replace local obstruction checks.
- B-03. ROOT-48 does not claim parity has symbolic, mystical, or biological
  meaning.
- B-04. ROOT-48 does not develop squarefree-reduction details or generalized
  right-hand sides beyond the stated branch.
- B-05. No biological, medical, fertility, pregnancy, embryology, or
  developmental claim is made.

## Conclusion

ROOT now has the global switch behind negative Pell: odd continued-fraction
periods produce a norm-`-1` seed, while even periods block the negative branch.
