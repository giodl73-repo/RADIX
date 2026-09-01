# Gaussian Unique Factorization

Status: working draft
Paper ID: ROOT-30
Claim stage: internal theorem proof

## Abstract

ROOT-28 proved Euclidean division in the Gaussian integers. ROOT-29 used that
division to prove gcds and Bezout identities. ROOT-30 closes the next algebra
debt: unique factorization in `Z[i]`.

The theorem is:

```text
Every nonzero nonunit in Z[i] factors into irreducibles,
and that factorization is unique up to order and units.
```

This still does not prove Fermat's two-square theorem. It supplies the
factorization machinery needed before the final number-theory step.

## 1. Units and Associates

The Gaussian units are the elements with norm `1`:

```text
1, -1, i, -i
```

Two Gaussian integers are associates if one is a unit times the other.
Unique factorization must be stated up to associates, because multiplying one
factor by `i` and another by `-i` does not change the product.

## 2. Existence by Norm Descent

Take a nonzero nonunit Gaussian integer `z`.

If `z` is irreducible, the factorization has one factor.

If `z` is reducible, then:

```text
z = ab
```

where neither `a` nor `b` is a unit. Since the norm is multiplicative:

```text
N(z) = N(a)N(b)
```

and nonunit factors have norm greater than `1`, both `N(a)` and `N(b)` are
strictly smaller than `N(z)`.

Repeat the same test on `a` and `b`. The norms are positive integers and
strictly decrease along every proper factor branch, so the process terminates.
The terminal factors are irreducible.

![Gaussian UFD chain](figures/gaussian-ufd-chain.svg)

## 3. Euclid's Lemma from Bezout

Let `pi` be irreducible. Suppose:

```text
pi divides ab
```

and suppose `pi` does not divide `a`.

Because `pi` is irreducible, any gcd of `pi` and `a` is either a unit or an
associate of `pi`. If `pi` does not divide `a`, the gcd must be a unit.

By ROOT-29 Bezout, there are Gaussian integers `x` and `y` such that:

```text
x pi + y a = 1
```

Multiply by `b`:

```text
x pi b + y ab = b
```

The first term is divisible by `pi`. The second term is divisible by `pi`
because `pi` divides `ab`. Therefore `pi` divides `b`.

So:

```text
pi divides ab -> pi divides a or pi divides b
```

This is Euclid's lemma.

## 4. Uniqueness

Assume two irreducible factorizations of the same nonzero nonunit:

```text
u p_1 p_2 ... p_m = v q_1 q_2 ... q_n
```

where `u` and `v` are units.

The irreducible `p_1` divides the product on the right. By repeated use of
Euclid's lemma, `p_1` divides some `q_j`. Since `q_j` is irreducible, `p_1`
and `q_j` are associates.

Cancel that associate pair and repeat. The process matches every irreducible
factor on one side with an associate factor on the other side. Therefore the
factorization is unique up to order and units.

## 5. What This Unlocks

ROOT can now say, as a draft internal theorem:

```text
Z[i] is a unique factorization domain.
```

That is a major step toward Fermat's two-square theorem, but it is not the
whole theorem. The remaining missing ingredient is the modular bridge:

```text
if p == 1 mod 4, then x^2 == -1 mod p has a solution
```

## 6. What ROOT Will Not Say

ROOT-30 does not say:

- Fermat's two-square theorem is proved here;
- the modular `sqrt(-1) mod p` lemma is proved here;
- unique factorization gives symbolic superiority to any prime class;
- publication citations are optional.

ROOT-30 may say:

```text
Euclidean division and Bezout identities make Z[i] a unique factorization
domain.
```

## 7. Review Notes

Must-fix before publication:

- cite a standard algebra source for the Euclidean-domain-to-UFD theorem;
- decide whether the internal proof should be expanded with formal induction;
- add the modular `sqrt(-1) mod p` lemma;
- return to ROOT-23 only after the modular bridge is closed.
