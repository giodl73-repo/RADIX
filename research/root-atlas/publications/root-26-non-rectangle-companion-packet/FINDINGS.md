# ROOT-26 Findings

F-01. `sqrt(11)` is not an integer-rectangle diagonal by ROOT-23's prime
classification boundary because:

```text
11 == 3 mod 4
```

F-02. `sqrt(19)` is not an integer-rectangle diagonal by the same boundary:

```text
19 == 3 mod 4
```

F-03. Both remain exactly constructible as mean proportionals:

```text
sqrt(11)^2 = 1 * 11
sqrt(19)^2 = 1 * 19
```

F-04. The figure should use equivalent visual grammar to ROOT-25: two rows,
explicit labels, and no decimal approximation.

F-05. The important distinction is representation route, not geometric status.
Rectangle rows and mean-proportional rows are different stages for exact roots.

## Boundaries

- B-01. Do not call non-rectangle roots incomplete, failed, or less geometric.
- B-02. Do not attach symbolic meaning to `3 mod 4`.
- B-03. Do not use the taller or wider construction row as visual rank.
- B-04. Do not make biological or developmental analogies.

## Conclusion

ROOT-26 balances the prime-root atlas. `sqrt(13)` and `sqrt(17)` show how
selected primes enter through rectangle diagonals; `sqrt(11)` and `sqrt(19)`
show how the same atlas keeps non-rectangle primes exact by construction.
