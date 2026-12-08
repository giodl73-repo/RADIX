# Constructible Root Proof Ladder

Status: source-hardened for private publication-facing use via ROOT-79
Owner: ROOT-78

## Theorem Ladder

ROOT-78 separates three claims that are easy to blur:

1. square-root constructions are allowed by straightedge and compass;
2. all straightedge-compass constructions stay inside quadratic extension
   towers;
3. `cuberoot(2)` is exact but not straightedge-compass constructible.

## Claim 1: Square Roots Are Constructible

If `a` and `b` are positive constructible lengths, the mean-proportional
construction builds a length `x` satisfying:

```text
x^2 = ab
```

So:

```text
x = sqrt(ab)
```

Taking `a = 1` and `b = n`, any positive constructible length `n` gives:

```text
sqrt(n)
```

as a constructible length.

This explains why non-rectangle prime roots such as `sqrt(7)` and `sqrt(11)`
are still geometrically constructible even when they are not integer-rectangle
diagonals.

## Claim 2: Straightedge-Compass Algebra Is Quadratic

Start with a coordinate field `K` containing the constructible coordinates
already built.

The allowed geometric moves are:

- line with line;
- line with circle;
- circle with circle.

A line-line intersection solves linear equations over `K`, so it uses only
field operations.

A line-circle or circle-circle intersection reduces to solving an equation of
degree at most `2` over `K`. Therefore the new coordinate lies either in `K`
or in a quadratic extension:

```text
K(sqrt(d))
```

for some `d` built from the previous coordinates.

Thus every straightedge-compass construction lives in a tower:

```text
Q = K0 subset K1 subset ... subset Kn
```

where each step has degree `1` or `2`.

## Claim 3: Degree Gate

If a number lies in a tower where every step has degree `1` or `2`, then the
total tower degree is a power of `2`:

```text
[Kn : Q] = 2^m
```

Any constructible algebraic number has degree over `Q` dividing that tower
degree. Therefore its degree must divide a power of `2`.

This does not mean every number of degree dividing a power of `2` is visibly
simple. It means no constructible algebraic number can have degree `3`.

## Claim 4: `cuberoot(2)` Is Not Constructible

The length needed to duplicate a cube satisfies:

```text
x^3 = 2
```

so:

```text
x = cuberoot(2)
```

The polynomial:

```text
t^3 - 2
```

has no rational root. The only rational-root candidates are:

```text
1, -1, 2, -2
```

and none is a root. A cubic with no rational root is irreducible over `Q`, so
`cuberoot(2)` has degree `3`.

Since `3` does not divide any power of `2`, `cuberoot(2)` cannot be a
straightedge-compass constructible length.

## Result For ROOT

ROOT now has the clean boundary:

| Root type | Example | Constructible? | Reason |
|---|---|---|---|
| square root | `sqrt(2)` | yes | diagonal or mean proportional |
| positive rational square root | `sqrt(7)` | yes | mean proportional |
| cube root | `cuberoot(2)` | no | degree `3` obstruction |

The lesson is not that square roots are better than cube roots. The lesson is
that classical straightedge-compass geometry is quadratic in its algebraic
engine.

## Publication Posture

ROOT-78 is proof-complete and source-hardened for private publication-facing
use after ROOT-79. Public release still needs:

- proof-polish review of the coordinate-intersection argument;
- final citation formatting;
- rights/licensing review for any quoted or adapted material;
- final role and licensing/visibility review.

## Boundary

This packet does not rank roots, attach symbolic meaning to constructibility,
or make mystical, biological, medical, fertility, pregnancy, embryology, or
developmental claims.
