# From Square to Cube

Status: working draft
Paper ID: ROOT-02
Claim stage: role-reviewed draft, not publication-ready

## Abstract

The diagonal of a square gives ROOT its first rupture: `sqrt(2)`. The diagonal
of a cube makes the next move. In a unit cube, the space diagonal has length
`sqrt(3)`. The result is not a new trick; it is the same right-triangle theorem
carried from a plane into volume.

## 1. Reusing the Square

ROOT-01 began with a square whose side length is `1`. Its diagonal has length
`sqrt(2)`.

Now place that square as the base of a cube. The cube adds one vertical edge,
also of length `1`. The space diagonal runs from one bottom corner to the
opposite top corner.

That space diagonal is the hypotenuse of a right triangle:

- one leg is the base diagonal, `sqrt(2)`;
- one leg is the vertical edge, `1`;
- the hypotenuse is the cube's space diagonal, call it `D`.

```text
D^2 = (sqrt(2))^2 + 1^2
D^2 = 2 + 1
D^2 = 3
D = sqrt(3)
```

![Unit cube space diagonal construction](figures/unit-cube-space-diagonal.svg)

## 2. The Coordinate Route

There is a second modern route. Put one corner of the unit cube at `(0,0,0)`
and the opposite corner at `(1,1,1)`.

The distance formula in three dimensions gives:

```text
D = sqrt((1 - 0)^2 + (1 - 0)^2 + (1 - 0)^2)
D = sqrt(1 + 1 + 1)
D = sqrt(3)
```

This proof is compact because the coordinate system carries the geometry. It
also makes a later ROOT pattern visible: roots appear as distances between
integer-coordinate points.

## 3. What Changed From `sqrt(2)`?

The square diagonal crosses a face. The cube diagonal crosses a body.

That is the whole dimensional step. `sqrt(2)` comes from two unit directions.
`sqrt(3)` comes from three. In the coordinate proof, this is almost too clean:

```text
sqrt(1^2 + 1^2)       = sqrt(2)
sqrt(1^2 + 1^2 + 1^2) = sqrt(3)
```

The theorem is the length claim. The interpretation is that moving from square
to cube makes dimensionality visible as a root.

## 4. Solid Geometry Without Anachronism

Euclid's later books treat solid geometry, and ROOT can cite Book XI as a
solid-geometry context. But this draft does not claim that Euclid wrote the
modern coordinate proof, or that the cube diagonal was historically discovered
in this exact way.

ROOT-02 uses modern notation openly. That keeps the construction clear while
protecting historical claims from overreach.

## 5. Exact Length Versus Picture

The figure is a projection. It helps the eye, but it is not the proof. The
screen angles are distorted; the named three-dimensional segments are what
matter.

The proof is the relationship among the actual cube segments:

- base diagonal: `sqrt(2)`;
- vertical edge: `1`;
- space diagonal: `sqrt(3)`.

## 6. Review Notes

Must-fix before publication:

- add formal citations or footnotes in the final publication format;
- decide whether to generalize to rectangular boxes in this paper;
- decide whether the lattice-distance pattern belongs here or in a later
  algebraic-world paper.
