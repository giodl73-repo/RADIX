# ROOT-43 Findings

F-01. For nonsquare positive integer `D`, the continued fraction algorithm for
`sqrt(D)` can be tracked with complete quotients:

```text
alpha_n = (sqrt(D) + P_n) / Q_n
```

F-02. A standard recurrence has integer states:

```text
a_n = floor((a_0 + P_n) / Q_n)
P_next = a_n Q_n - P_n
Q_next = (D - P_next^2) / Q_n
```

where:

```text
a_0 = floor(sqrt(D))
```

F-03. The recurrence preserves the complete-quotient form when the divisibility
condition is maintained by the algorithm.

F-04. A publication proof must show that normalized states `(P_n, Q_n)` remain
inside a finite set. The standard bounds are:

```text
0 <= P_n < sqrt(D)
0 < Q_n
Q_n divides D - P_n^2
```

with bounded `Q_n` under the normalized complete-quotient process.

F-05. Because `sqrt(D)` is irrational for nonsquare `D`, the continued fraction
does not terminate.

F-06. A nonterminating sequence of states drawn from a finite set must repeat a
state. Once a complete-quotient state repeats, the partial quotients repeat.

F-07. Therefore the continued fraction for `sqrt(D)` is eventually periodic.

## Boundaries

- B-01. ROOT-43 proves only the forward square-root direction at draft level.
- B-02. ROOT-43 does not prove the reverse direction from eventual periodicity
  to quadratic irrationality.
- B-03. ROOT-43 does not claim all irrational numbers have periodic continued
  fractions.
- B-04. No symbolic, mystical, biological, medical, fertility, pregnancy,
  embryology, or developmental claim is made.

## Conclusion

ROOT now has a draft proof mechanism behind its square-root continued-fraction
examples. The heart of the proof is finite state return, not decimal
inspection.
