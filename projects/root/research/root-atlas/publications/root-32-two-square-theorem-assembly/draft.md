# Two-Square Theorem Assembly

Status: working draft
Paper ID: ROOT-32
Claim stage: internal theorem assembly, publication citations still needed

## Abstract

ROOT-23 stated Fermat's two-square theorem as the classification behind prime
rectangle diagonals. ROOT-27 through ROOT-31 built the proof chain needed for
the hard direction.

ROOT-32 assembles that chain:

```text
odd prime p == 1 mod 4 -> p = a^2 + b^2
```

This is now an internal draft theorem route, conditional on Wilson's theorem
being cited or proved.

## 1. Inputs

ROOT-30 gives the algebraic setting:

```text
Z[i] is a unique factorization domain.
```

ROOT-31 gives the modular input for primes `p == 1 mod 4`:

```text
x^2 == -1 mod p
```

using Wilson's theorem.

## 2. Enter the Gaussian Factor

From:

```text
x^2 == -1 mod p
```

we get:

```text
p divides x^2 + 1
```

In the Gaussian integers:

```text
x^2 + 1 = (x + i)(x - i)
```

So:

```text
p divides (x + i)(x - i)
```

![Two-square theorem assembly](figures/two-square-assembly.svg)

## 3. Why `p` Is Not Gaussian-Prime

The rational integer `p` divides a Gaussian integer `a + bi` exactly when `p`
divides both coordinates `a` and `b`.

If `p` divided `x + i`, then `p` would divide the imaginary coordinate `1`.
That is impossible. The same argument applies to `x - i`.

So `p` divides the product:

```text
(x + i)(x - i)
```

but divides neither factor.

In a UFD, irreducibles are prime. Therefore `p` cannot be irreducible as a
Gaussian integer. It has a nontrivial factorization:

```text
p = alpha beta
```

## 4. Take Norms

Both `alpha` and `beta` are nonunits. Taking norms:

```text
N(p) = N(alpha)N(beta)
```

Since `p` is a rational integer:

```text
N(p) = p^2
```

The norms of nonunits are integers greater than `1`. Since `p` is prime, the
only possible split is:

```text
N(alpha) = p
N(beta) = p
```

Write:

```text
alpha = a + bi
```

Then:

```text
p = N(alpha)
p = a^2 + b^2
```

That is the desired representation.

## 5. What This Gives ROOT-23

ROOT-23 already proved:

```text
odd prime p == 3 mod 4 -> p is not a sum of two squares
```

ROOT-32 now supplies the hard converse as an internal draft theorem route:

```text
odd prime p == 1 mod 4 -> p is a sum of two squares
```

Together with the special case:

```text
2 = 1^2 + 1^2
```

the prime classification becomes:

```text
prime p = a^2 + b^2 iff p = 2 or p == 1 mod 4
```

Publication wording must still say that Wilson's theorem and the Gaussian UFD
chain need external citation or expanded proof before public release.

## 6. What ROOT Will Not Say

ROOT-32 does not say:

- Wilson's theorem is proved in ROOT;
- public citation debt is closed;
- `p == 1 mod 4` primes are symbolically superior;
- the theorem gives any biological or historical claim.

ROOT-32 may say:

```text
ROOT now has an internal draft proof route for the hard direction of Fermat's
two-square theorem.
```

## 7. Review Notes

Must-fix before publication:

- cite or prove Wilson's theorem;
- add external algebra citations for UFD machinery or expand ROOT-28 through
  ROOT-30 into publication-grade proofs;
- update ROOT-23's claim-stage wording with care;
- decide whether the prime-root atlas is ready for a buyer-facing sample.
