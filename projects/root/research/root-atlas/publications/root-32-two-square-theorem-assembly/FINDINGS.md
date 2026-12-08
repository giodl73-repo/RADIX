# ROOT-32 Findings

F-01. For an odd prime `p == 1 mod 4`, ROOT-31 gives:

```text
x^2 == -1 mod p
```

conditional on Wilson's theorem.

F-02. Therefore:

```text
p divides x^2 + 1
```

and in `Z[i]`:

```text
x^2 + 1 = (x + i)(x - i)
```

F-03. Rational `p` cannot divide `x + i` in `Z[i]`, because that would require
`p` to divide both the real coordinate `x` and the imaginary coordinate `1`.
The same holds for `x - i`.

F-04. If `p` were Gaussian-prime, then from:

```text
p divides (x + i)(x - i)
```

it would divide one of the factors. Since it divides neither, `p` is not
Gaussian-prime.

F-05. In the UFD `Z[i]`, a nonzero nonunit that is not prime has a nontrivial
factorization:

```text
p = alpha beta
```

with both factors nonunits.

F-06. Taking norms:

```text
N(p) = p^2 = N(alpha)N(beta)
```

Since both factors are nonunits, both norms are greater than `1`. Because `p`
is rational prime, the only possibility is:

```text
N(alpha) = N(beta) = p
```

Writing `alpha = a + bi` gives:

```text
p = N(alpha) = a^2 + b^2
```

## Boundaries

- B-01. ROOT-32 is an internal theorem assembly, not publication-ready until
  Wilson and algebra source debt are closed.
- B-02. ROOT-32 proves the `p == 1 mod 4` direction only; ROOT-23 already
  carries the elementary `p == 3 mod 4` obstruction.
- B-03. The congruence split is theorem structure, not symbolic rank.
- B-04. No historical priority claim is made.

## Conclusion

ROOT-32 assembles the hard direction of Fermat's two-square theorem from the
Gaussian chain. The prime-root atlas can now point to an internal proof route:
modular root, Gaussian factorization, norms, then rectangle-diagonal
representation.
