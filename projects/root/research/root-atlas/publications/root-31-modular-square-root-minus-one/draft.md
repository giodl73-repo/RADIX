# Modular Square Root of Minus One

Status: working draft
Paper ID: ROOT-31
Claim stage: conditional lemma proof

## Abstract

ROOT-30 proved the unique-factorization machinery in the Gaussian integers.
The remaining input for the `p == 1 mod 4` direction of Fermat's two-square
theorem is modular:

```text
x^2 == -1 mod p
```

ROOT-31 proves that input from Wilson's theorem.

Wilson's theorem itself remains a source or proof dependency. ROOT-31 proves
the step:

```text
Wilson + p == 1 mod 4 -> x^2 == -1 mod p
```

## 1. Wilson's Theorem

Wilson's theorem says that for prime `p`:

```text
(p - 1)! == -1 mod p
```

ROOT-31 uses Wilson as a theorem dependency. It does not prove Wilson here.

## 2. Half-Factorial Split

Let:

```text
x = ((p - 1) / 2)!
```

Split the factorial:

```text
(p - 1)! = 1 * 2 * ... * ((p - 1) / 2)
          * ((p + 1) / 2) * ... * (p - 2) * (p - 1)
```

The first half is `x`.

The second half is congruent modulo `p` to:

```text
(-((p - 1) / 2)) * ... * (-2) * (-1)
```

That is the same lower-half product with `(p - 1) / 2` negative signs.

![Wilson half-factorial pairing](figures/wilson-half-factorial-pairing.svg)

## 3. The Sign Count

If:

```text
p == 1 mod 4
```

then:

```text
(p - 1) / 2
```

is even.

Therefore the upper-half negative signs multiply to `+1`, and:

```text
(p - 1)! == x * x mod p
(p - 1)! == x^2 mod p
```

Wilson says:

```text
(p - 1)! == -1 mod p
```

so:

```text
x^2 == -1 mod p
```

## 4. Why ROOT Needs This

ROOT-30 proved that `Z[i]` has unique factorization. ROOT-31 supplies the
modular trigger that makes an ordinary prime `p == 1 mod 4` split in the
Gaussian integers.

The final assembly is still one step away:

```text
x^2 == -1 mod p
-> p divides x^2 + 1
-> p divides (x + i)(x - i) in Z[i]
-> p is not Gaussian-prime
-> p factors as (a + bi)(a - bi)
-> p = a^2 + b^2
```

ROOT-31 records this as the next interface, not as a completed proof here.

## 5. What ROOT Will Not Say

ROOT-31 does not say:

- Wilson's theorem is proved here;
- Fermat's two-square theorem is fully proved here;
- `p == 1 mod 4` carries symbolic rank;
- modular square roots have biological meaning.

ROOT-31 may say:

```text
For primes p == 1 mod 4, Wilson's theorem gives a square root of -1 modulo p.
```

## 6. Review Notes

Must-fix before publication:

- cite or prove Wilson's theorem;
- decide whether ROOT-32 assembles the final Gaussian proof;
- return to ROOT-23 only after final theorem status is updated;
- keep the proof boundary visible in any buyer-facing sample packet.
