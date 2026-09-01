# Mean-Proportional Prime Roots

Status: working draft
Paper ID: ROOT-24
Claim stage: construction draft, not publication-ready

## Abstract

ROOT-23 split prime roots into rectangle-diagonal and non-rectangle-diagonal
cases. That classification is useful, but it can mislead the eye. A prime root
that is not an integer-rectangle diagonal is not less geometric.

ROOT-24 gives those roots a construction route. The key object is the mean
proportional between `1` and `p`:

```text
1 : sqrt(p) = sqrt(p) : p
```

Equivalently:

```text
sqrt(p)^2 = 1 * p
```

The construction uses a semicircle and a perpendicular height. For `p = 7`,
that height is `sqrt(7)`.

## 1. The Construction

Start with a segment `AB` of length `1 + p`. Choose point `C` on the segment so
that:

```text
AC = 1
CB = p
```

Draw a semicircle with `AB` as diameter. Raise the perpendicular from `C` to
meet the semicircle at `D`.

![Mean proportional construction for sqrt(7)](figures/mean-proportional-sqrt7.svg)

The constructed height is:

```text
CD = sqrt(p)
```

For `p = 7`, this gives:

```text
CD = sqrt(7)
```

## 2. Why the Height Is a Root

Triangle `ADB` is a right triangle because angle `ADB` stands on the diameter
of the semicircle. Segment `CD` is the altitude from the right angle to the
hypotenuse.

The altitude theorem says:

```text
CD^2 = AC * CB
```

Since `AC = 1` and `CB = p`:

```text
CD^2 = 1 * p
CD^2 = p
CD = sqrt(p)
```

This is the whole construction. No decimal approximation is needed.

## 3. Why This Matters for Prime Roots

ROOT-23 showed that primes such as `7`, `11`, `19`, `23`, `31`, `43`, and `47`
do not appear as integer-sided rectangle diagonals. But they still have exact
geometric construction routes.

The difference is:

| Representation | Example | What it proves |
|---|---|---|
| integer rectangle | `sqrt(13) = sqrt(2^2 + 3^2)` | a simple Pythagorean diagonal exists |
| mean proportional | `sqrt(7)^2 = 1 * 7` | an exact constructible length exists |

That distinction gives ROOT cleaner language. A rectangle is one stage for a
root; it is not geometry itself.

## 4. What ROOT Will Not Say

ROOT-24 does not say:

- non-rectangle roots are less geometric;
- the vertical height has hidden symbolic meaning;
- a construction diagram is the same as a historical claim;
- decimal length is the root.

ROOT-24 may say:

```text
Every positive prime root can be built as a mean proportional between 1 and
the prime.
```

## 5. Review Notes

Must-fix before publication:

- cite a standard source for the right-angle-in-a-semicircle theorem;
- cite or prove the right-triangle altitude theorem;
- decide whether `sqrt(11)` and `sqrt(19)` get separate figures;
- keep symbolic interpretation out unless explicitly labeled.
