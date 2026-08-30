# The Root Inside Phi

Status: working draft
Paper ID: ROOT-03
Claim stage: role-reviewed draft, not publication-ready

## Abstract

The golden ratio is often introduced as a symbol, a pattern, or a rumor about
nature. ROOT-03 starts somewhere stricter: with the equation `x^2 = x + 1`.
Solving that equation exposes the root inside phi:
`phi = (1 + sqrt(5)) / 2`.

The deeper claim is not that `sqrt(5)` is exotic. It is that `sqrt(5)` appears
when a quantity is required to contain a scaled copy of itself. Phi is the
positive fixed point of "one plus reciprocal," the ratio that makes a whole
line repeat the relation of its parts, and the pentagonal proportion that turns
fivefold geometry into algebra.

## 1. The Equation

Suppose a positive number has the property that its square is one more than
itself:

```text
x^2 = x + 1
```

Move all terms to one side:

```text
x^2 - x - 1 = 0
```

Apply the quadratic formula:

```text
x = (1 +/- sqrt(1 + 4)) / 2
x = (1 +/- sqrt(5)) / 2
```

There are two roots:

```text
(1 + sqrt(5)) / 2
(1 - sqrt(5)) / 2
```

The golden ratio, phi, is the positive one:

```text
phi = (1 + sqrt(5)) / 2
```

This is ROOT-03's core claim: `sqrt(5)` is not decoration around phi. It is
inside phi's exact algebraic identity.

## 2. The Fixed Point

The equation gives the two identities that make phi structurally useful:

```text
phi^2 = phi + 1
1 / phi = phi - 1
```

The first says multiplication by phi is the same as adding one copy of the
previous scale. The second says removing the unit part leaves a reciprocal
copy. This is the first "magic" worth keeping: phi is not merely a number near
`1.618`. It is a scale relation whose excess and reciprocal are the same size.

The same relation can be written:

```text
x = 1 + 1 / x
```

Multiplying by `x` returns `x^2 = x + 1`. That means phi can be read as the
stable value of repeatedly asking for a number that is one plus its own
reciprocal:

```text
1 + 1/(1 + 1/(1 + 1/(...)))
```

This is the bridge from algebra into recurrence. The same square root appears
whether we solve the quadratic directly or let the self-similar demand unfold
as a continued fraction.

## 3. The Segment

Euclid's language is not "golden ratio." The older phrase is extreme and mean
ratio: a line is cut so that the whole is to the larger part as the larger part
is to the smaller.

In modern notation:

```text
(a + b) / a = a / b
```

Normalize the smaller part to `b = 1`, and call the larger part `a = x`.

```text
(x + 1) / x = x / 1
x + 1 = x^2
x^2 = x + 1
```

The segment brings us back to the same equation, and therefore to the same
root:

```text
x = phi = (1 + sqrt(5)) / 2
```

![Extreme and mean ratio segment](figures/extreme-mean-ratio.svg)

This segment model supplies a discipline for every later claim:

- whole-to-large must equal large-to-small;
- the large part is not arbitrarily beautiful, it is forced by the equality;
- the root appears only after the proportion is translated into algebra.

Euclid gives ROOT-03 two separate anchors here. Book VI Definition 3 names the
relation. Book VI Proposition 30 gives the construction problem: cut a finite
line in that ratio. Book II Proposition 11 is an earlier geometric route to a
closely related division, though its proof language belongs to the geometric
algebra of Book II rather than to modern symbolic algebra.

ROOT should preserve that distinction. We may use algebra to expose `sqrt(5)`,
but Euclid's construction does not "derive the formula" in our notation. It
constructs the relation, and the formula is our translation.

## 4. The Conjugate

The second root, `(1 - sqrt(5)) / 2`, should not be erased. It is negative,
approximately `-0.618...`, and it is phi's algebraic conjugate.

Let:

```text
psi = (1 - sqrt(5)) / 2
```

Then:

```text
phi + psi = 1
phi * psi = -1
psi = -1 / phi
```

This pairing matters because Fibonacci closed forms use both roots, not phi
alone:

```text
F_n = (phi^n - psi^n) / sqrt(5)
```

ROOT-03 does not need to make the closed form its center, but it should keep
the conjugate visible. The negative root is the algebraic shadow that makes the
integer recurrence come out exactly.

## 5. The Pentagon Bridge

The square gave ROOT-01 `sqrt(2)` through a diagonal. The cube gave ROOT-02
`sqrt(3)` through a space diagonal. The pentagon gives ROOT-03 a different
kind of diagonal: not a direct Pythagorean length from perpendicular axes, but
a chord relation inside fivefold symmetry.

In a regular pentagon, the diagonal-to-side ratio is phi. One clean derivation
uses Ptolemy's theorem on a cyclic quadrilateral made from four consecutive
vertices of the pentagon. Let the side length be `1`, and let the pentagon
diagonal be `d`.

The quadrilateral has side lengths:

```text
1, 1, 1, d
```

and diagonals:

```text
d, d
```

Ptolemy's theorem says:

```text
d * d = 1 * 1 + 1 * d
d^2 = d + 1
```

So `d` satisfies the same equation as the segment ratio:

```text
d = phi = (1 + sqrt(5)) / 2
```

![Pentagon diagonal ratio](figures/pentagon-diagonal-ratio.svg)

This is the first geometric deepening of ROOT-03. Phi is not only a cut on a
line; it is also the ratio between two natural lengths inside regular
fivefold geometry. The pentagram pushes the same idea harder: intersecting
diagonals divide one another into golden sections, and the central pentagon
repeats the outer pentagon at a smaller scale. That belongs in this paper only
when the diagram is exact enough to carry the claim.

## 6. Fibonacci as Boundary, Not License

Fibonacci ratios approach phi:

```text
1/1, 2/1, 3/2, 5/3, 8/5, 13/8, ...
```

The recurrence is:

```text
F_{n+1} = F_n + F_{n-1}
```

If the ratio of successive terms settles toward a value `r`, then the next
ratio must obey:

```text
r = 1 + 1 / r
```

That is the same fixed-point equation as before. This is why Fibonacci enters
ROOT-03: not as a nature claim, but as a dynamic route to the same algebraic
object. The recurrence keeps adding the last two scales, and the ratio between
successive scales approaches the number whose excess is its reciprocal.

This belongs in ROOT-03 because it explains why phi is not only a static ratio
but also a limit approached by recurrence. It does not prove that every spiral,
plant, shell, building, or artwork is golden.

ROOT-04 owns that boundary. ROOT-03 may open the door to Fibonacci, but it does
not walk into natural-form claims yet.

## 7. What `sqrt(5)` Generates

In ROOT-01, `sqrt(2)` came from the square diagonal. In ROOT-02, `sqrt(3)` came
from the cube diagonal. In ROOT-03, `sqrt(5)` enters through a quadratic
relationship and a ratio construction.

That difference matters. `sqrt(5)` is not introduced here as a diagonal alone.
It is introduced as the root that lets a self-similar proportion solve itself.

| Paper | Root | First structure | Generating question |
|---|---:|---|---|
| ROOT-01 | `sqrt(2)` | unit square | What is the diagonal of a unit square? |
| ROOT-02 | `sqrt(3)` | unit cube | What is the space diagonal of a unit cube? |
| ROOT-03 | `sqrt(5)` | extreme/mean ratio and pentagon | What ratio reproduces itself between whole and parts? |

This table prevents ROOT from flattening all roots into "diagonal facts." Some
roots arise from metric extension across dimensions. Here, `sqrt(5)` arises
when a proportion becomes recursive.

The symbolic temptation is obvious: phi seems to promise harmony, growth, and
secret order. ROOT's rule is stricter. First the equation. Then the
construction. Then recurrence. Interpretation comes last.

## 8. Source Notes

ROOT-03 rests on these source classes:

- algebraic theorem: self-contained quadratic derivation above;
- fixed-point theorem: direct manipulation of `x = 1 + 1/x`;
- classical ratio vocabulary: Euclid Book VI Definition 3;
- classical construction context: Euclid Book II Proposition 11 and Book VI
  Proposition 30;
- pentagonal bridge: regular pentagon diagonal-to-side derivation through
  Ptolemy's theorem;
- historical reception: MacTutor and later sources;
- Fibonacci convergence: open mathematics teaching sources.

The paper avoids biological and phyllotaxis claims. Those belong in ROOT-04 or
later papers after source review.

## 9. Review Notes

Must-fix before publication:

- add formal citations or footnotes in the final publication format;
- strengthen the pentagon source chain beyond teaching references;
- decide whether the conjugate deserves a short visual note;
- keep cultural symbolism short unless sourced.
