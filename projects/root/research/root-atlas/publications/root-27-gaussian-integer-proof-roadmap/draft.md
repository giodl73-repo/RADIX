# Gaussian Integer Proof Roadmap

Status: working draft
Paper ID: ROOT-27
Claim stage: proof roadmap, not completed proof

## Abstract

ROOT-23 classified prime roots by whether the prime under the radical can be
written as a sum of two squares. ROOT-25 and ROOT-26 made both representation
routes visible. ROOT-27 now asks what it would take to prove the hard half of
the classification inside ROOT.

The answer is not another rectangle. The next object is the Gaussian integer:

```text
a + bi
```

with integer `a` and `b`.

Its norm is:

```text
N(a + bi) = a^2 + b^2
```

That norm is exactly the sum-of-two-squares expression behind prime rectangle
diagonals.

## 1. From Rectangle to Norm

ROOT-23 began with the rectangle condition:

```text
p = a^2 + b^2
```

In the Gaussian integers, the same expression appears as a norm:

```text
N(a + bi) = a^2 + b^2
```

So the question:

```text
Is sqrt(p) an integer-rectangle diagonal?
```

can be translated into:

```text
Is there a Gaussian integer with norm p?
```

![Gaussian norm roadmap](figures/gaussian-norm-roadmap.svg)

## 2. Why This Is Deeper

The norm is multiplicative:

```text
N(zw) = N(z)N(w)
```

This lets a geometric-looking question about diagonals become an algebraic
question about factors. ROOT-23's table is therefore not just a list of lucky
rectangles. It is a surface view of a factorization pattern in `Z[i]`.

## 3. Easy Direction Already in ROOT

ROOT-23 already contains the elementary obstruction:

```text
odd prime p == 3 mod 4 -> p is not a sum of two squares
```

That part only needs squares modulo `4`.

## 4. Hard Direction Roadmap

The converse is the missing depth:

```text
prime p == 1 mod 4 -> p = a^2 + b^2
```

ROOT-27 does not prove this. It records the expected proof ladder:

```text
1. Work in Z[i].
2. Use the norm N(a + bi) = a^2 + b^2.
3. Establish enough division/factorization behavior in Z[i].
4. Show p == 1 mod 4 gives a nontrivial square root of -1 modulo p.
5. Use that modular root to show p is not prime in Z[i].
6. Factor p as (a + bi)(a - bi).
7. Take norms to obtain p = a^2 + b^2.
```

Each step needs either a proof or a source before ROOT can promote the theorem.

## 5. What ROOT Will Not Say

ROOT-27 does not say:

- Fermat's two-square theorem is now proved in ROOT;
- the real and imaginary axes have symbolic rank;
- `p == 1 mod 4` primes are better than `p == 3 mod 4` primes;
- a roadmap is the same as a proof;
- Gaussian integers are being introduced for decoration.

ROOT-27 may say:

```text
The Gaussian integer norm is the algebraic bridge between rectangle diagonals
and Fermat's two-square theorem.
```

## 6. Review Notes

Must-fix before publication:

- add a source or proof for Euclidean division in `Z[i]`;
- add a source or proof for unique factorization in `Z[i]`;
- add a source or proof for the `sqrt(-1) mod p` lemma when `p == 1 mod 4`;
- decide whether ROOT-28 writes the proof or keeps ROOT-23 as cited theorem.
