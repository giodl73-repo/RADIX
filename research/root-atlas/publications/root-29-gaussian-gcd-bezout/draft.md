# Gaussian GCD and Bezout

Status: working draft
Paper ID: ROOT-29
Claim stage: internal lemma proof

## Abstract

ROOT-28 proved Euclidean division in the Gaussian integers. ROOT-29 turns that
division lemma into an algorithm.

Given Gaussian integers `alpha` and `beta`, not both zero, repeated division
produces a greatest common divisor. The same division equations can be run
backward to produce a Bezout identity:

```text
g = x alpha + y beta
```

This is still not Fermat's two-square theorem. It is the next proof machine
part needed before ROOT can responsibly talk about unique factorization in
`Z[i]`.

## 1. Repeated Division

Start with:

```text
alpha_0 = alpha
alpha_1 = beta
```

Use ROOT-28 repeatedly:

```text
alpha_0 = q_0 alpha_1 + alpha_2
alpha_1 = q_1 alpha_2 + alpha_3
alpha_2 = q_2 alpha_3 + alpha_4
...
```

At each nonzero remainder:

```text
N(alpha_{k+2}) < N(alpha_{k+1})
```

Because the norm takes nonnegative integer values, this strictly decreasing
sequence cannot continue forever.

![Gaussian gcd and Bezout](figures/gaussian-gcd-bezout.svg)

## 2. Last Nonzero Remainder

The algorithm stops when a remainder is zero:

```text
alpha_{n-1} = q_{n-1} alpha_n + 0
```

The last nonzero remainder `alpha_n` divides `alpha_{n-1}`. Then the previous
division equation shows it divides `alpha_{n-2}`, and so on backward through
the chain.

Therefore `alpha_n` divides both original inputs `alpha` and `beta`.

## 3. Greatest Common Divisor

Now take any common divisor `d` of `alpha` and `beta`.

From:

```text
alpha_0 = q_0 alpha_1 + alpha_2
```

if `d` divides `alpha_0` and `alpha_1`, then `d` divides `alpha_2`.
Repeating this forward, `d` divides every remainder, including the last
nonzero remainder `alpha_n`.

So `alpha_n` is a greatest common divisor up to multiplication by a unit:

```text
1, -1, i, -i
```

## 4. Bezout Identity

The same equations can be solved backward. The last nonzero remainder is:

```text
g = alpha_n
```

Each earlier substitution expresses `g` as a Gaussian-integer linear
combination of the two previous remainders. Continuing backward eventually
gives:

```text
g = x alpha + y beta
```

with:

```text
x, y in Z[i]
```

This is the Bezout identity in the Gaussian integers.

## 5. What This Unlocks

GCD and Bezout machinery make later factorization proofs possible. The next
proof target is not Fermat's theorem directly; it is the algebra step that
connects Euclidean domains to unique factorization.

ROOT-29 keeps that dependency visible.

## 6. What ROOT Will Not Say

ROOT-29 does not say:

- unique factorization is proved here;
- Fermat's two-square theorem is proved here;
- the modular `sqrt(-1) mod p` lemma is proved here;
- gcd descent has symbolic meaning.

ROOT-29 may say:

```text
Euclidean division gives a terminating gcd algorithm and Bezout identities in
Z[i].
```

## 7. Review Notes

Must-fix before publication:

- decide whether ROOT-30 proves the Euclidean-domain-to-UFD chain;
- cite or prove the unit normalization convention for gcds;
- add the modular lemma for primes `p == 1 mod 4`;
- keep ROOT-23's theorem classification labeled until the proof chain is
  closed.
