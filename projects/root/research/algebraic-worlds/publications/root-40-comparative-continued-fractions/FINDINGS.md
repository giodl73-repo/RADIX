# ROOT-40 Findings

F-01. The continued fraction for `sqrt(2)` is:

```text
[1; 2, 2, 2, ...]
```

with initial convergents:

```text
1/1, 3/2, 7/5, 17/12
```

F-02. The continued fraction for `sqrt(3)` is:

```text
[1; 1, 2, 1, 2, ...]
```

or:

```text
[1; overline(1, 2)]
```

with initial convergents:

```text
1/1, 2/1, 5/3, 7/4
```

F-03. The continued fraction for `sqrt(5)` is:

```text
[2; 4, 4, 4, ...]
```

with initial convergents:

```text
2/1, 9/4, 38/17, 161/72
```

F-04. The first term records the integer part of the root. The repeated part
records the return of a transformed remainder.

F-05. `sqrt(2)` and `sqrt(5)` have period length `1`; `sqrt(3)` has period
length `2`.

## Boundaries

- B-01. ROOT-40 is a comparative approximation draft, not a proof of the full
  periodic continued-fraction theorem.
- B-02. ROOT-40 does not claim all irrationals repeat.
- B-03. ROOT-40 does not treat repetition as symbolic or mystical evidence.
- B-04. No biological, medical, fertility, pregnancy, embryology, or
  developmental claim is made.

## Conclusion

ROOT now has a small comparative atlas for quadratic irrational approximation.
The patterns differ, but the repeated structure is the shared signature ROOT
will later source-gate as the quadratic-irrational continued-fraction theorem.
