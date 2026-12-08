# Prime Rectangle Diagonals

Status: working draft
Paper ID: ROOT-23
Claim stage: classification draft, not publication-ready

## Abstract

ROOT-22 asked which prime roots have a clean first picture. ROOT-23 narrows the
question:

```text
When is sqrt(p) the diagonal of an integer-sided rectangle?
```

The answer is a sum-of-two-squares question. A rectangle with whole-number
sides `a` and `b` has diagonal:

```text
sqrt(a^2 + b^2)
```

So `sqrt(p)` is an integer-rectangle diagonal exactly when:

```text
p = a^2 + b^2
```

For primes, the classification is clean: `2` works, and odd primes work exactly
when they are congruent to `1 mod 4`. This is a theorem statement, not a
mystical prime split.

## 1. Rectangle Diagonal Condition

Take a rectangle with side lengths `a` and `b`. Its diagonal `d` satisfies:

```text
d^2 = a^2 + b^2
d = sqrt(a^2 + b^2)
```

If we want `d = sqrt(p)`, then:

```text
p = a^2 + b^2
```

This is why `sqrt(13)` has a clean rectangle:

```text
13 = 2^2 + 3^2
```

and why `sqrt(17)` does too:

```text
17 = 1^2 + 4^2
```

## 2. The Easy Obstruction

Squares modulo `4` are only `0` or `1`.

If an odd prime `p` were a sum of two squares:

```text
p = a^2 + b^2
```

then `a` and `b` cannot both be even. They also cannot both be odd, because
then:

```text
a^2 + b^2 == 1 + 1 == 2 mod 4
```

but an odd prime is either `1 mod 4` or `3 mod 4`, never `2 mod 4`.

So one square must contribute `0 mod 4` and the other must contribute `1 mod
4`. Therefore:

```text
p == 1 mod 4
```

That proves the obstruction:

```text
if odd prime p == 3 mod 4, then p is not a sum of two squares
```

and therefore `sqrt(p)` is not the diagonal of an integer-sided rectangle.

## 3. The Full Classification

Fermat's two-square theorem supplies the converse:

```text
prime p = a^2 + b^2 iff p = 2 or p == 1 mod 4
```

ROOT-23 does not prove the hard direction. It records it as the classification
that organizes the prime-root atlas.

ROOT-27 through ROOT-33 now supply an internal draft proof route for the
classification:

- ROOT-27 maps two-square representations into Gaussian integer norms.
- ROOT-28 proves Euclidean division in `Z[i]`.
- ROOT-29 derives Gaussian gcds and Bezout identities.
- ROOT-30 proves the Gaussian unique-factorization chain.
- ROOT-31 derives `x^2 == -1 mod p` for primes `p == 1 mod 4`.
- ROOT-32 assembles the hard direction of Fermat's two-square theorem.
- ROOT-33 proves Wilson's theorem, closing ROOT-31's theorem dependency.

This upgrades the internal status from cited classification to supported draft
chain. It does not make the public article publication-ready until external
citations and proof exposition are added.

## 4. Small Prime Table

![Prime rectangle diagonal classification](figures/prime-rectangle-diagonals.svg)

| Prime | Mod 4 | Integer rectangle? | Representation route |
|---:|---:|---|---|
| 2 | 2 | yes | `1^2 + 1^2` |
| 3 | 3 | no | mean-proportional construction |
| 5 | 1 | yes | `1^2 + 2^2`; phi remains ROOT's first representation |
| 7 | 3 | no | mean-proportional construction |
| 11 | 3 | no | mean-proportional construction |
| 13 | 1 | yes | `2^2 + 3^2` |
| 17 | 1 | yes | `1^2 + 4^2` |
| 19 | 3 | no | mean-proportional construction |
| 23 | 3 | no | mean-proportional construction |
| 29 | 1 | yes | `2^2 + 5^2` |
| 31 | 3 | no | mean-proportional construction |
| 37 | 1 | yes | `1^2 + 6^2` |
| 41 | 1 | yes | `4^2 + 5^2` |
| 43 | 3 | no | mean-proportional construction |
| 47 | 3 | no | mean-proportional construction |

## 5. What This Teaches ROOT

The split is real, but its meaning is mathematical:

- `p == 1 mod 4` primes can become rectangle diagonals;
- `p == 3 mod 4` primes need another construction route;
- `2` is the special even prime and the first square diagonal.

This does not rank primes. It classifies representations.

## 6. What ROOT Will Not Say

ROOT-23 does not say:

- `1 mod 4` primes are better than `3 mod 4` primes;
- the mod-4 split has hidden symbolic force;
- rectangle visibility is the same as constructibility;
- the present paper alone proves Fermat's theorem.

ROOT-23 may say:

```text
Prime roots divide into rectangle-diagonal and non-rectangle-diagonal
representations by a standard two-square theorem.
```

## 7. Review Notes

Must-fix before publication:

- cite a standard source for Fermat's two-square theorem;
- decide whether ROOT-23 should summarize ROOT-27 through ROOT-33 or keep them
  as separate proof dependencies;
- add a mean-proportional construction figure for the non-rectangle rows;
- keep symbolic interpretation out unless explicitly labeled.
