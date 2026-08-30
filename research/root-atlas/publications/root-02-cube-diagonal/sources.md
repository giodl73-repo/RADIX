# ROOT-02 Source Cluster

Paper: `root-02-cube-diagonal`
Title: From Square to Cube

## Claim Support Map

| Claim | Label | Source support | Risk |
|---|---|---|---|
| The space diagonal of a unit cube has length `sqrt(3)`. | theorem / construction | Two Pythagorean applications; three-dimensional distance formula. | Do not make this sound like a separate mysterious law. |
| The cube diagonal can be derived from the square diagonal. | construction | ROOT-01 plus right triangle formed by base diagonal, vertical edge, and space diagonal. | Must be visually clear despite 3D projection. |
| The same result follows from distance between `(0,0,0)` and `(1,1,1)`. | theorem | OpenStax three-dimensional distance formula. | Coordinate proof is modern analytic geometry, not Euclid. |
| Euclid's later books treat solid geometry. | cited source claim | Euclid Book XI source and historical summaries. | Avoid claiming Euclid derived the cube diagonal in this modern notation unless sourced. |
| `sqrt(3)` marks a dimensional step from plane to volume. | interpretation | ROOT framing grounded by construction. | Must remain interpretation, not theorem. |

## Primary and Near-Primary Sources

| Source | Source class | Use in paper |
|---|---|---|
| Euclid, *Elements*, Book XI, Joyce edition, https://aleph0.clarku.edu/~djoyce/java/elements/bookXI/bookXI.html | classical text / edited online edition | Solid-geometry context and vocabulary. |
| Euclid, *Elements*, Book I, Proposition 47, Joyce edition, https://aleph0.clarku.edu/~djoyce/elements/bookI/propI47.html | classical text / edited online edition | Pythagorean theorem route reused from ROOT-01. |

## Modern Mathematical Sources

| Source | Source class | Use in paper |
|---|---|---|
| OpenStax, *Calculus Volume 3*, Section 2.2, "Vectors in Three Dimensions," https://openstax.org/books/calculus-volume-3/pages/2-2-vectors-in-three-dimensions | open textbook | Three-dimensional distance formula. |
| OpenStax, *Calculus Volume 3*, Chapter 2 Key Concepts, https://openstax.org/books/calculus-volume-3/pages/2-key-concepts | open textbook summary | Compact formula reference for distance in three dimensions. |

## Source-Custody Notes

- Use Euclid Book XI only for solid-geometry context unless a specific
  proposition is later cited.
- Use OpenStax for modern coordinate notation.
- Treat "from plane to volume" as ROOT interpretation, not as a source claim.
- ROOT-02 does not need historical controversy unless a later source note finds
  one.

## Next Source Tasks

1. Find a concise source for the body diagonal of a rectangular prism if a
   direct citation is needed.
2. Decide whether to generalize from unit cube to rectangular box
   `sqrt(a^2 + b^2 + c^2)` in this paper or defer it.
3. Check whether a later lattice-distance note should cover `sqrt(n)` as the
   distance from the origin to integer-coordinate points.
