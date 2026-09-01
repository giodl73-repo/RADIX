# Gaussian Euclidean Division

Status: working draft
Paper ID: ROOT-28
Claim stage: internal lemma proof

## Abstract

ROOT-27 identified the Gaussian-integer route toward Fermat's two-square
theorem. The first serious proof obligation is Euclidean division in `Z[i]`.

ROOT-28 proves that obligation:

```text
for alpha, beta in Z[i], beta != 0
there exist q, r in Z[i] such that
alpha = q beta + r
and N(r) < N(beta)
```

This does not prove Fermat's theorem. It proves one piece of the algebraic
machine ROOT will need before that theorem can be internal.

## 1. Setup

Let:

```text
alpha, beta in Z[i]
beta != 0
```

Divide in the complex numbers:

```text
z = alpha / beta
```

Choose the Gaussian integer `q = m + ni` nearest to `z`, by rounding the real
and imaginary coordinates of `z` to nearest integers.

Set:

```text
r = alpha - q beta
```

Then:

```text
alpha = q beta + r
```

So the only work is proving:

```text
N(r) < N(beta)
```

## 2. Nearest-Lattice Bound

![Nearest Gaussian integer](figures/nearest-gaussian-integer.svg)

Because `q` is chosen by nearest-integer rounding:

```text
|Re(z - q)| <= 1/2
|Im(z - q)| <= 1/2
```

Therefore:

```text
N(z - q) <= (1/2)^2 + (1/2)^2
N(z - q) <= 1/2
N(z - q) < 1
```

The inequality is strict enough for Euclidean division because `1/2 < 1`.

## 3. Remainder Norm

Since:

```text
r = alpha - q beta
```

and:

```text
z = alpha / beta
```

we have:

```text
r = beta(z - q)
```

Using multiplicativity of the norm:

```text
N(r) = N(beta)N(z - q)
```

Since `N(z - q) < 1`:

```text
N(r) < N(beta)
```

This proves Euclidean division in `Z[i]`.

## 4. What This Unlocks

Euclidean division is the start of the factorization machine. It supports:

- a Euclidean algorithm;
- greatest common divisors;
- principal ideal behavior;
- unique factorization after additional proof.

ROOT-28 proves only the division step. The downstream algebra still needs its
own packet or source references.

## 5. What ROOT Will Not Say

ROOT-28 does not say:

- Fermat's two-square theorem is proved;
- unique factorization is proved here;
- the modular `sqrt(-1) mod p` step is proved here;
- lattice geometry carries hidden symbolic meaning.

ROOT-28 may say:

```text
Gaussian integers admit Euclidean division by the norm.
```

## 6. Review Notes

Must-fix before publication:

- decide whether to cite or prove the Euclidean-domain-to-UFD chain;
- add a downstream packet for gcd and unique factorization;
- add the modular lemma for primes `p == 1 mod 4`;
- keep ROOT-23's theorem classification labeled until the full chain is closed.
