# Non-Rectangle Companion Packet

Status: working draft
Paper ID: ROOT-26
Claim stage: visual construction packet, not publication-ready

## Abstract

ROOT-25 gave the rectangle-positive side of the prime-root atlas two visible
rows: `sqrt(13)` and `sqrt(17)`. ROOT-26 gives the non-rectangle side the same
treatment.

The examples are:

```text
sqrt(11)
sqrt(19)
```

Both primes satisfy:

```text
p == 3 mod 4
```

so ROOT-23 says they do not appear as integer-sided rectangle diagonals. But
ROOT-24 gives them an exact construction as mean proportionals between `1` and
`p`.

## 1. The Companion Need

If ROOT only draws the rectangle-positive primes, the atlas can accidentally
teach the wrong lesson. The reader may infer that non-rectangle prime roots are
less visual.

ROOT-26 prevents that mistake. It shows that the representation changes while
the geometric exactness remains.

## 2. Construction Rule

Start with a diameter split into:

```text
AC = 1
CB = p
```

Draw the semicircle on `AB`. Raise the perpendicular from `C` to the semicircle
at `D`.

Then:

```text
CD^2 = AC * CB
CD^2 = 1 * p
CD = sqrt(p)
```

![Non-rectangle companion packet](figures/non-rectangle-companion-packet.svg)

## 3. Two Worked Rows

For `sqrt(11)`:

```text
AC = 1
CB = 11
CD^2 = 1 * 11
CD = sqrt(11)
```

For `sqrt(19)`:

```text
AC = 1
CB = 19
CD^2 = 1 * 19
CD = sqrt(19)
```

No decimal approximation is part of the claim.

## 4. Representation Pairing

ROOT now has paired visual routes:

| Route | Example packet | What the reader sees |
|---|---|---|
| integer rectangle | ROOT-25 | a diagonal of whole-number sides |
| mean proportional | ROOT-26 | a constructed height between `1` and `p` |

The pairing is the point. The atlas should teach that a number can be exact,
irrational, constructible, and differently represented.

## 5. What ROOT Will Not Say

ROOT-26 does not say:

- `11` or `19` carries hidden symbolic meaning;
- non-rectangle roots are less geometric;
- the semicircle construction is a historical claim;
- the diagram proves Fermat's two-square theorem;
- decimal approximation is needed for the root.

ROOT-26 may say:

```text
Prime roots that are not integer-rectangle diagonals still have exact
mean-proportional constructions.
```

## 6. Review Notes

Must-fix before publication:

- cite the right-angle-in-a-semicircle theorem;
- cite or prove the altitude theorem;
- cite the two-square obstruction through ROOT-23;
- decide whether this packet joins ROOT-25 in a buyer-facing sample.
