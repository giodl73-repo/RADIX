# ROOT-52 Findings

F-01. For:

```text
sqrt(D) = [a0; overline(a1, ..., aL)]
```

the first-period endpoint convergent is:

```text
p_{L-1} / q_{L-1}
```

Here `p_{L-1}/q_{L-1}` uses partial quotients through `a_{L-1}`. In the
standard square-root expansion, the displayed period block closes with
`aL = 2a0`.

F-02. The endpoint-sign scaffold is:

```text
p_{L-1}^2 - D q_{L-1}^2 = (-1)^L
```

F-03. When `L` is odd, the endpoint gives:

```text
x^2 - D y^2 = -1
```

with:

```text
x = p_{L-1}, y = q_{L-1}
```

F-04. When `L` is even, the endpoint gives a norm `1` unit candidate, not a
negative Pell seed.

F-05. ROOT-49's odd-period rows match the formula:

```text
D = 2, L = 1, endpoint norm = -1
D = 5, L = 1, endpoint norm = -1
D = 10, L = 1, endpoint norm = -1
D = 13, L = 5, endpoint norm = -1
D = 17, L = 1, endpoint norm = -1
D = 26, L = 1, endpoint norm = -1
D = 29, L = 5, endpoint norm = -1
```

F-06. ROOT-52 does not complete the even-period nonexistence proof. It supplies
the endpoint-sign bridge needed for the seed-producing direction.

## Boundaries

- B-01. ROOT-52 is a proof-appendix scaffold, not a publication-ready proof.
- B-02. ROOT-52 does not prove the full iff form of the negative Pell theorem.
- B-03. ROOT-52 does not remove the need for standard continued-fraction
  citations.
- B-04. ROOT-52 does not assign symbolic meaning to parity or norm signs.
- B-05. No biological, medical, fertility, pregnancy, embryology, or
  developmental claim is made.

## Conclusion

ROOT now has the seed-producing half of the negative Pell parity mechanism:
the one-period endpoint has sign `(-1)^L`, so odd period gives norm `-1`.
