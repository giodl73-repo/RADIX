# ROOT-35: Constructible Root Boundary

Status: draft-started
Claim stage: theorem-boundary draft, not publication-ready

## 1. Why Constructibility Comes Next

ROOT began with specific square roots:

- `sqrt(2)` as the diagonal of a square;
- `sqrt(3)` as the space diagonal of a unit cube;
- `sqrt(5)` as the root inside phi;
- prime roots as rectangle diagonals or mean-proportional constructions.

Those are not isolated tricks. They point to a larger fact: classical
straightedge-compass geometry is built from operations that repeatedly produce
quadratic relations.

## 2. The Constructible Move

Start with a unit segment. From that beginning, straightedge and compass
constructions can produce new points by intersecting:

- line with line;
- line with circle;
- circle with circle.

When translated into coordinates, these intersections require only rational
field operations and solving equations of degree at most two.

The algebraic shape is:

```text
K -> K(sqrt(d))
```

where `K` is the current field of available lengths and `d` is expressible from
the lengths already built.

This is the deeper reason square roots keep appearing.

## 3. Status Map

![Constructible root boundary](figures/constructible-root-boundary.svg)

| Geometric act | Algebraic act | ROOT examples |
|---|---|---|
| Copy, add, subtract, multiply, divide lengths | field operations | scaling diagrams and ratio work |
| Draw a diagonal | solve a quadratic relation | `sqrt(2)`, `sqrt(3)`, `sqrt(5)` |
| Raise a mean proportional | solve `x^2 = ab` | ROOT-24, ROOT-26 |
| Intersect circles and lines | at most quadratic solving | constructible-number tower |

## 4. The Boundary

Constructible lengths sit inside a tower of quadratic extensions:

```text
Q = K0 subset K1 subset K2 subset ... subset Kn
```

where each step has degree `1` or `2`.

That means a constructible algebraic length has degree over the rationals equal
to a power of two, or a divisor of such a tower degree.

So ROOT must not say:

- every algebraic root is constructible;
- every polynomial equation has a straightedge-compass solution;
- visual exactness means geometric constructibility in the classical sense.

The boundary matters because it lets ROOT talk about square roots with more
confidence and later talk about cubic impossibility with discipline.

## 5. What This Adds to Prime Roots

ROOT-23 classified prime roots by integer-rectangle diagonal availability.
ROOT-24 showed that non-rectangle prime roots still have exact
mean-proportional constructions.

ROOT-35 explains why both facts can coexist:

- rectangle diagonal is a special representation;
- constructibility is a broader geometric status;
- prime class modulo `4` controls the rectangle representation, not the
  existence of an exact constructible length.

For every positive rational `p`, the mean-proportional construction can build
`sqrt(p)` from segments of length `1` and `p`. The prime-root split is therefore
about representation type, not about whether the root belongs to classical
geometry.

## 6. Publication Gate

ROOT-78 later consolidates ROOT-35 and ROOT-36 into an internal proof-complete
constructible-root ladder.

ROOT-35 needs source hardening before publication:

- cite a standard constructible-number theorem;
- give a coordinate proof that line and circle intersections require at most
  quadratic solving;
- add examples showing why cube duplication and angle trisection fail in
  general;
- decide how much abstract field language belongs in a public ROOT article.

## 7. Boundary

ROOT-35 does not assign symbolic value to constructible roots. It does not rank
roots by purity or importance. It also does not make biological, medical,
fertility, pregnancy, embryology, or developmental claims.

## 8. Next Move

The next algebraic-world paper can go two directions:

1. build a proof appendix for constructible-number towers; or
2. use cube duplication as the first impossibility case, showing why not every
   natural-looking geometric problem is root-solvable by straightedge and
   compass.
