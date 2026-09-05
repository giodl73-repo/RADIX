# Prime Root Theorem Consolidation

Status: internal theorem packet
Owner: ROOT-74

## Theorem

Let `p` be prime. Then `sqrt(p)` is the diagonal of an integer-sided rectangle
if and only if:

```text
p = 2 or p == 1 mod 4
```

The equivalent arithmetic statement is:

```text
p = a^2 + b^2 for integers a,b iff p = 2 or p == 1 mod 4
```

For ROOT, the theorem says which prime roots are directly visible as
integer-rectangle diagonals.

## Proof Spine

The rectangle condition is immediate from Pythagoras:

```text
diagonal^2 = a^2 + b^2
```

So `sqrt(p)` is an integer-rectangle diagonal exactly when:

```text
p = a^2 + b^2
```

The special case is:

```text
2 = 1^2 + 1^2
```

For odd primes, two directions remain.

## Direction 1: The Obstruction

Squares modulo `4` are only `0` or `1`.

If an odd prime `p` is a sum of two squares, then the two squares cannot both
be even and cannot both be odd. If both were odd:

```text
a^2 + b^2 == 1 + 1 == 2 mod 4
```

but an odd prime is never `2 mod 4`.

Therefore one square is `0 mod 4` and one square is `1 mod 4`, so:

```text
p == 1 mod 4
```

This proves:

```text
odd prime p == 3 mod 4 -> p is not an integer-rectangle diagonal root
```

## Direction 2: The Gaussian Converse

Assume `p` is an odd prime and:

```text
p == 1 mod 4
```

ROOT-33 proves Wilson's theorem. ROOT-31 uses Wilson's theorem to produce:

```text
x^2 == -1 mod p
```

So:

```text
p divides x^2 + 1
```

In `Z[i]`:

```text
x^2 + 1 = (x + i)(x - i)
```

Thus `p` divides a product in the Gaussian integers.

ROOT-28 through ROOT-30 establish the internal Gaussian machinery: Euclidean
division, gcd/Bezout, and unique factorization. In that setting, if `p` were
Gaussian-prime it would divide one of the factors. But rational `p` divides
`x + i` only if it divides both coordinates `x` and `1`, which is impossible.
The same holds for `x - i`.

Therefore `p` is not Gaussian-prime. It has a nontrivial factorization:

```text
p = alpha beta
```

Taking Gaussian norms:

```text
N(p) = p^2 = N(alpha)N(beta)
```

Since `alpha` and `beta` are nonunits, their norms are integers greater than
`1`. Since `p` is rational-prime, the only nontrivial split is:

```text
N(alpha) = p
```

Write:

```text
alpha = a + bi
```

Then:

```text
p = N(alpha) = a^2 + b^2
```

So every prime `p == 1 mod 4` is an integer-rectangle diagonal root.

## Result For The Prime-Root Atlas

The atlas split is now internally proof-complete:

| Prime class | Rectangle diagonal? | Reason |
|---|---|---|
| `p = 2` | yes | `2 = 1^2 + 1^2` |
| odd `p == 1 mod 4` | yes | Gaussian converse gives `p = a^2 + b^2` |
| odd `p == 3 mod 4` | no | mod-4 obstruction |

Examples:

| Root | Rectangle row |
|---|---|
| `sqrt(2)` | `1 by 1` |
| `sqrt(5)` | `1 by 2` |
| `sqrt(13)` | `2 by 3` |
| `sqrt(17)` | `1 by 4` |
| `sqrt(29)` | `2 by 5` |
| `sqrt(37)` | `1 by 6` |
| `sqrt(41)` | `4 by 5` |

Non-rectangle prime roots such as `sqrt(3)`, `sqrt(7)`, `sqrt(11)`, and
`sqrt(19)` remain constructible by other routes. The theorem classifies one
representation, not geometric worth.

## Publication Posture

ROOT-74 is proof-complete for private internal use. Public release still needs:

- standard source citations for the two-square theorem;
- citation or expanded proof polish for Wilson's theorem;
- source support for Gaussian Euclidean-domain and UFD facts;
- a decision about whether the final publication is a proof appendix, visual
  atlas sheet, or both.

## Boundary

This packet does not rank prime classes, attach symbolic meaning to residues,
or make mystical, biological, medical, fertility, pregnancy, embryology, or
developmental claims.
