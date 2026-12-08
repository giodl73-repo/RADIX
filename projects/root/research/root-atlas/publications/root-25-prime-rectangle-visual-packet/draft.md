# Prime Rectangle Visual Packet

Status: working draft
Paper ID: ROOT-25
Claim stage: visual packet assembly, not theorem proof

## Abstract

ROOT-23 classified which prime roots can appear as integer-rectangle
diagonals. ROOT-24 restored the non-rectangle side by showing that roots such
as `sqrt(7)` remain exactly constructible through a mean-proportional
semicircle construction.

ROOT-25 turns back to the rectangle side and asks for a teachable sample: what
does the classification look like before it becomes a table?

The first two examples are:

```text
sqrt(13) from 2^2 + 3^2
sqrt(17) from 1^2 + 4^2
```

## 1. Why These Two Roots

`sqrt(5)` already belongs to ROOT's first triad because it generates phi:

```text
phi = (1 + sqrt(5)) / 2
```

So the next rectangle-positive prime roots should move beyond the opening
symbols while staying easy to inspect. `13` and `17` are ideal first rows:

```text
13 = 2^2 + 3^2
17 = 1^2 + 4^2
```

Each identity makes an integer-sided rectangle whose diagonal is the relevant
prime root.

## 2. The Diagram Row

![Prime rectangle visual packet](figures/prime-rectangle-visual-packet.svg)

For a rectangle with sides `a` and `b`, the diagonal `d` satisfies:

```text
d^2 = a^2 + b^2
```

So if:

```text
a^2 + b^2 = p
```

then:

```text
d = sqrt(p)
```

The diagram should let the reader see both the rectangle and the arithmetic
identity without translating through a table first.

## 3. Two Worked Rows

For `sqrt(13)`:

```text
a = 2
b = 3
d^2 = 2^2 + 3^2
d^2 = 13
d = sqrt(13)
```

For `sqrt(17)`:

```text
a = 1
b = 4
d^2 = 1^2 + 4^2
d^2 = 17
d = sqrt(17)
```

These are exact representations. No decimal approximation is needed.

## 4. Packet Use

The packet can become a bridge between two experiences:

| Reader sees | Mathematical content |
|---|---|
| rectangle with whole-number sides | Pythagorean theorem |
| prime under a square root | diagonal length |
| `2^2 + 3^2 = 13` | sum-of-two-squares representation |
| ROOT-23 table | classification by Fermat's theorem |
| ROOT-24 semicircle | construction route for non-rectangle primes |

This makes ROOT's prime-root atlas more than a list. It becomes a set of
inspectable representation routes.

## 5. What ROOT Will Not Say

ROOT-25 does not say:

- `13` or `17` is symbolically superior to `7` or `11`;
- the two diagrams prove Fermat's two-square theorem;
- rectangle visibility is the same as all geometric meaning;
- decimal approximation is the reason the roots are useful.

ROOT-25 may say:

```text
Some prime roots become visible as integer-rectangle diagonals because the
prime decomposes as a sum of two squares.
```

## 6. Buyer-Facing Readiness

This is close to sample-ready because it teaches with exact diagrams and a
small amount of arithmetic. It is not publication-ready until the source ledger
has external citations for the Pythagorean theorem and Fermat's two-square
theorem, or until ROOT chooses to keep it as an internal draft packet.

## 7. Review Notes

Must-fix before publication:

- cite a standard source for the Pythagorean theorem;
- cite or defer Fermat's two-square theorem with an explicit note;
- decide whether this is a standalone sample or an insert into ROOT-22;
- keep the non-rectangle route visible so the packet does not accidentally
  rank prime roots.
