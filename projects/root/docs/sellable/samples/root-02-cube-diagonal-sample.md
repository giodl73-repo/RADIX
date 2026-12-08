# Sample Module: From Square to Cube

Status: buyer-facing sample
Source paper: `research/root-atlas/publications/root-02-cube-diagonal/`
Packet: `Roots, Phi, and Form`

## Teaching Promise

The square diagonal gives `sqrt(2)`. The cube diagonal shows the same theorem
moving from a flat face into volume.

This sample module teaches:

1. reuse the square diagonal as a base;
2. add one vertical unit edge;
3. compute the space diagonal;
4. label the dimensional interpretation without turning it into a new mystery.

## Core Diagram

![Unit cube space diagonal construction](../../../research/root-atlas/publications/root-02-cube-diagonal/figures/unit-cube-space-diagonal.svg)

## Script

Start with a unit cube. The base is a unit square, so its diagonal is
`sqrt(2)`.

The space diagonal runs from one bottom corner to the opposite top corner. It
forms a right triangle with:

- one leg `sqrt(2)`;
- one vertical leg `1`;
- one hypotenuse `D`.

```text
D^2 = (sqrt(2))^2 + 1^2
D^2 = 2 + 1
D = sqrt(3)
```

The cube does not need a new theorem. It needs the old right-triangle relation
used in one more dimension.

## Coordinate Check

Put one cube corner at `(0,0,0)` and the opposite corner at `(1,1,1)`.

```text
D = sqrt((1 - 0)^2 + (1 - 0)^2 + (1 - 0)^2)
D = sqrt(1 + 1 + 1)
D = sqrt(3)
```

The coordinate proof is modern notation. It is useful for teaching, but it is
not presented as Euclid's method.

## Claim Boundaries

| Sentence | Claim class | Safe use |
|---|---|---|
| The space diagonal of a unit cube has length `sqrt(3)`. | theorem / construction | Teach directly with the diagram. |
| The cube diagonal reuses the square diagonal. | construction | Show the right triangle inside the cube. |
| Coordinates give the same result. | theorem | Label as modern analytic geometry. |
| `sqrt(3)` makes dimension visible. | interpretation | Use as ROOT framing, not a theorem. |
| Euclid used this coordinate proof. | unsafe claim | Do not use. |

## Why This Works for a Packet

This module creates the first progression in the packet:

```text
sqrt(2): two unit directions
sqrt(3): three unit directions
```

The buyer gets a visual step from plane to volume and a clear example of ROOT's
boundary discipline.

## Sources

1. Euclid, `Elements`, Book I, Proposition 47, Joyce edition:
   https://aleph0.clarku.edu/~djoyce/elements/bookI/propI47.html
2. Euclid, `Elements`, Book XI, Joyce edition:
   https://aleph0.clarku.edu/~djoyce/java/elements/bookXI/bookXI.html
3. OpenStax, `Calculus Volume 3`, Section 2.2:
   https://openstax.org/books/calculus-volume-3/pages/2-2-vectors-in-three-dimensions
