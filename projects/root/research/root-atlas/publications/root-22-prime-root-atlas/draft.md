# Prime Root Atlas

Status: working draft
Paper ID: ROOT-22
Claim stage: theorem-and-atlas draft, not publication-ready

## Abstract

ROOT began with three vivid cases:

```text
sqrt(2) -> square diagonal
sqrt(3) -> cube diagonal
sqrt(5) -> phi generator
```

ROOT-22 turns those examples into an atlas question. For a prime `p`, what does
`sqrt(p)` generate, and how does it first become visible?

The common theorem is simple:

```text
if p is prime, sqrt(p) is irrational
```

The geometry is less uniform. Some prime roots are immediate diagonals of
integer-sided rectangles. Some are better introduced through solid geometry,
proportion, or mean-proportional construction. The point is not to rank
primes. The point is to keep proof, construction, and representation separate.

## 1. The General Prime-Root Proof

Let `p` be prime. Suppose, for contradiction, that `sqrt(p)` is rational. Then:

```text
sqrt(p) = a / b
```

where `a` and `b` are whole numbers with no common factor. Squaring both sides:

```text
p = a^2 / b^2
a^2 = p b^2
```

So `p` divides `a^2`. Because `p` is prime, `p` divides `a`. Write:

```text
a = pk
```

Then:

```text
p^2 k^2 = p b^2
p k^2 = b^2
```

So `p` divides `b^2`, and therefore `p` divides `b`. Now both `a` and `b`
share a factor `p`, contradicting the assumption that `a / b` was in lowest
terms.

Therefore `sqrt(p)` is irrational.

This is the theorem spine of the prime-root atlas.

## 2. Construction Is Not Representation

Every `sqrt(n)` for a positive whole number `n` can be constructed as a length
with classical geometric methods. But an atlas should ask a sharper visual
question:

```text
What representation makes this root legible?
```

For `sqrt(2)`, the answer is the unit square. For `sqrt(3)`, the answer is the
unit cube. For `sqrt(5)`, the answer is not just a rectangle; it is the
quadratic relation inside phi and the pentagon.

That is ROOT's deeper pattern: the first good picture depends on the structure
that summons the root.

## 3. Small Prime-Root Atlas

| Prime | Root | First ROOT representation | Claim class |
|---:|---|---|---|
| 2 | `sqrt(2)` | unit square diagonal | theorem / construction |
| 3 | `sqrt(3)` | unit cube diagonal | theorem / solid construction |
| 5 | `sqrt(5)` | phi equation and pentagon relation | theorem / algebraic construction |
| 7 | `sqrt(7)` | mean-proportional construction | construction placeholder |
| 11 | `sqrt(11)` | mean-proportional construction | construction placeholder |
| 13 | `sqrt(13)` | diagonal of a `2` by `3` rectangle | theorem / construction |
| 17 | `sqrt(17)` | diagonal of a `1` by `4` rectangle | theorem / construction |
| 19 | `sqrt(19)` | mean-proportional construction | construction placeholder |

The rectangle rows use the Pythagorean theorem:

```text
sqrt(13) = sqrt(2^2 + 3^2)
sqrt(17) = sqrt(1^2 + 4^2)
```

The placeholder rows are not weaker. They simply need a different
representation route.

## 4. What the Atlas Learns

The first observation is that "prime" and "visually simple" are different
properties.

`sqrt(13)` can be shown with a clean rectangle diagonal. `sqrt(7)` cannot be
shown as an integer-leg plane diagonal, because `7` is not a sum of two square
numbers. But `sqrt(7)` is still constructible and still exactly defined.

This lets ROOT ask better questions:

- Which roots are diagonal lengths?
- Which roots are proportion roots?
- Which roots require a construction without a memorable integer rectangle?
- Which roots open a classification theorem?

## 5. Deferred Classification

There is a deeper theorem about which primes are sums of two squares. ROOT-22
does not prove it. It only records the need for a later classification paper.

For now the rule is:

```text
examples first, classification later
```

That keeps the atlas useful without overloading the first prime-root note.

## 6. What ROOT Will Not Say

ROOT-22 does not say:

- prime roots have hidden personalities;
- one prime root is more sacred than another;
- decimal approximations are the root;
- lack of a rectangle diagram means lack of geometry.

ROOT-22 may say:

```text
Prime roots share an irrationality theorem, but their best first
representations differ.
```

## 7. Review Notes

Must-fix before publication:

- add formal source references for mean-proportional construction;
- decide whether to add a figure for `sqrt(13)` and `sqrt(17)`;
- decide whether Fermat's two-square theorem becomes ROOT-23 or a later
  algebraic-world paper;
- keep symbolic interpretation out unless explicitly labeled.
