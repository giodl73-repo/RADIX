# ROOT-29 Findings

F-01. ROOT-28 gives division with remainder in `Z[i]`:

```text
alpha = q beta + r
N(r) < N(beta)
```

F-02. Repeating division creates a strictly decreasing sequence of
nonnegative integer norms:

```text
N(alpha_0) > N(alpha_1) > N(alpha_2) > ...
```

once zero remainders are excluded. Therefore the algorithm terminates.

F-03. The last nonzero remainder divides the previous remainder, then divides
back through every earlier remainder. It is therefore a common divisor of the
original two Gaussian integers.

F-04. Any common divisor of the original pair divides every remainder in the
chain. Therefore it divides the last nonzero remainder.

F-05. The last nonzero remainder is a gcd up to multiplication by a unit
`1`, `-1`, `i`, or `-i`.

F-06. Back-substitution through the division equations gives:

```text
g = x alpha + y beta
```

for some `x, y in Z[i]`.

## Boundaries

- B-01. ROOT-29 proves gcd and Bezout machinery, not the full UFD theorem.
- B-02. ROOT-29 does not prove Fermat's two-square theorem.
- B-03. ROOT-29 does not prove the modular `sqrt(-1) mod p` step.
- B-04. Algorithmic descent has no symbolic or mystical meaning here.

## Conclusion

ROOT-29 turns Euclidean division into working algebra. The Gaussian integers
now have gcds and Bezout identities in ROOT's internal proof chain, which makes
the future unique-factorization step a controlled next move rather than a
black box.
