# ROOT-36: Cube Duplication Boundary

Status: draft-started
Claim stage: theorem-boundary draft, not publication-ready

## 1. Why This Problem Matters

ROOT-35 opened the constructible-number boundary: straightedge-compass geometry
can build lengths through field operations and repeated square-root
extensions.

Cube duplication is the first clean test of that boundary. The problem is easy
to state:

```text
Given a unit cube, construct the side length of a cube with twice its volume.
```

The answer is not a square root. It is a cube root.

## 2. The Algebraic Translation

A unit cube has volume:

```text
1^3 = 1
```

A cube with twice the volume has volume:

```text
2
```

If its side length is `x`, then:

```text
x^3 = 2
```

So the required length is:

```text
x = cuberoot(2)
```

## 3. Status Map

![Cube duplication boundary](figures/cube-duplication-boundary.svg)

The constructibility question is not whether `cuberoot(2)` is meaningful or
exact. It is exact. The question is whether it can be built by the specific
classical tools of straightedge and compass.

## 4. Why the Length Fails the Quadratic-Tower Gate

The number `cuberoot(2)` satisfies:

```text
t^3 - 2 = 0
```

The polynomial `t^3 - 2` has no rational root. By the rational root test, any
rational root must divide `2`, so the only candidates are:

```text
1, -1, 2, -2
```

None of them makes `t^3 - 2` equal to zero.

A cubic polynomial with no rational root is irreducible over the rationals.
Therefore `cuberoot(2)` has degree `3` over `Q`.

ROOT-35's constructible-number boundary says constructible lengths sit inside
towers of quadratic extensions. Those towers have total degree a power of two.
Degree `3` cannot divide a power of two.

So:

```text
cuberoot(2) is not straightedge-compass constructible
```

## 5. What This Teaches ROOT

This is ROOT's first negative boundary result:

- `sqrt(2)` is constructible by a square diagonal;
- `sqrt(p)` is constructible by a mean proportional when `p` is positive and
  rational;
- `cuberoot(2)` is exact but not straightedge-compass constructible.

This distinction matters. ROOT should not equate "root" with "constructible."
The kind of root and the algebraic degree both matter.

## 6. What ROOT Will Not Say

ROOT-36 does not say:

- cube roots are less important than square roots;
- cubic equations are never constructible;
- classical tool limits are metaphysical limits;
- impossibility means mathematical failure.

The statement is narrower:

```text
The specific length cuberoot(2) cannot be constructed by straightedge and
compass from a unit segment.
```

## 7. Publication Gate

ROOT-78 later consolidates this degree obstruction with the constructible-root
quadratic tower into an internal proof-complete ladder.

Before publication, ROOT-36 needs:

- a cited constructible-number theorem;
- a cited account of cube duplication as a classical impossibility problem;
- a proof-expansion pass for the degree argument;
- a clear note separating exact algebraic definition from classical geometric
  constructibility.

## 8. Next Move

ROOT can now continue in either direction:

1. angle trisection as another impossibility case; or
2. quadratic fields as the positive algebraic home of square roots.
