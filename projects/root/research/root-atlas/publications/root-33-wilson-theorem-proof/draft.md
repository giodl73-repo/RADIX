# Wilson Theorem Proof

Status: working draft
Paper ID: ROOT-33
Claim stage: internal theorem proof

## Abstract

ROOT-31 used Wilson's theorem to produce a square root of `-1` modulo primes
`p == 1 mod 4`. ROOT-32 then used that modular root to assemble the hard
direction of Fermat's two-square theorem.

Wilson was still an open dependency. ROOT-33 proves it:

```text
(p - 1)! == -1 mod p
```

for prime `p`.

## 1. Nonzero Residues Have Inverses

Work modulo a prime `p`. The nonzero residues are:

```text
1, 2, 3, ..., p - 1
```

Each nonzero residue has a multiplicative inverse modulo `p`. In other words,
for each nonzero `a`, there is a nonzero `b` such that:

```text
ab == 1 mod p
```

## 2. Which Residues Pair With Themselves?

A residue is its own inverse when:

```text
x^2 == 1 mod p
```

Equivalently:

```text
x^2 - 1 == 0 mod p
```

or:

```text
(x - 1)(x + 1) == 0 mod p
```

Since `p` is prime, a product is `0 mod p` only when one factor is `0 mod p`.
So:

```text
x == 1 mod p
```

or:

```text
x == -1 mod p
```

The only self-inverse residues are `1` and `p - 1`.

![Wilson inverse pairing](figures/wilson-inverse-pairing.svg)

## 3. Pair Everything Else

Every other nonzero residue pairs with a distinct inverse:

```text
a * a^{-1} == 1 mod p
```

So in the full product:

```text
1 * 2 * 3 * ... * (p - 2) * (p - 1)
```

all non-self-inverse residues cancel into inverse pairs whose products are
`1`.

The only unpaired factors are:

```text
1
```

and:

```text
p - 1 == -1 mod p
```

Therefore:

```text
(p - 1)! == 1 * (-1) mod p
(p - 1)! == -1 mod p
```

That is Wilson's theorem.

## 4. What This Unlocks

ROOT-31 no longer needs to cite Wilson as an unwritten theorem. It can point to
ROOT-33 as internal draft proof support.

ROOT-32 also improves: its two-square theorem assembly is no longer
conditional on an unproved internal dependency, though publication still needs
external citation or expanded proof polish.

## 5. What ROOT Will Not Say

ROOT-33 does not say:

- external citations are unnecessary for publication;
- Wilson's theorem is historically sourced here;
- inverse pairs have symbolic meaning;
- this proof changes the geometric interpretation of prime roots.

ROOT-33 may say:

```text
Wilson's theorem follows by inverse-pairing the nonzero residues modulo a
prime.
```

## 6. Review Notes

Must-fix before publication:

- cite a standard number theory source for Wilson's theorem;
- decide whether to expand inverse existence using integer Bezout;
- update ROOT-31 and ROOT-32 theorem-stage wording after role approval;
- keep historical claims out unless sourced.
