# The Golden Angle

Status: working draft
Paper ID: ROOT-05
Claim stage: role-reviewed draft, not publication-ready

## Abstract

ROOT-05 derives the golden angle before allowing it near plants. The smaller
golden angle is not a botanical slogan. It is the angle:

```text
360 / phi^2 ~= 137.5 degrees
```

It appears when a circle is divided in the golden ratio. From there, ROOT can
study repeated turns, rational alignment, Fibonacci approximants, and finally
phyllotaxis. The order matters: circle first, model second, biology later.

## 1. Divide the Circle

Let a full turn be:

```text
T = 360 degrees
```

Divide the turn into a larger angle `A` and a smaller angle `g` so that:

```text
A / g = phi
A + g = T
```

Then:

```text
A = phi * g
phi * g + g = T
g(phi + 1) = T
```

Because:

```text
phi^2 = phi + 1
```

the smaller angle is:

```text
g = T / phi^2
g = 360 / phi^2
g ~= 137.5 degrees
```

The larger companion angle is:

```text
A = T - g = 360 / phi
A ~= 222.5 degrees
```

![Golden angle circle split](figures/golden-angle-circle.svg)

ROOT should name both. In common use, "the golden angle" usually means the
smaller angle, about `137.5` degrees. The larger angle is the same division
seen from the other side of the circle.

## 2. From Angle to Turn Fraction

Angles are often easier to compare as fractions of a full turn.

The smaller golden angle has turn fraction:

```text
g / T = 1 / phi^2
```

Using `1 / phi = phi - 1`, this can also be written:

```text
1 / phi^2 = 2 - phi
```

So the golden turn is:

```text
0.381966...
```

of a full rotation. The larger companion turn is:

```text
1 / phi = 0.618033...
```

The two are complements. Turning forward by the smaller angle or backward by
the larger angle describes the same split.

## 3. Why Rational Turns Align

If a repeated turn is rational, it eventually lands on an old radial direction.
For example, a turn of `1/3` of a circle produces three directions. A turn of
`2/5` produces five directions. A turn of `5/13` produces thirteen directions.

That can be beautiful, but it is not evenly exploratory. Exact repetition
creates spokes.

An irrational turn never repeats exactly. Each placement misses every previous
radial direction. This does not prove biological optimality, but it explains
why irrational rotation is the mathematical gateway to spacing.

## 4. Why Phi Is the Hard Case

Not all irrational turns behave the same way. Some are closely approximated by
small-denominator fractions, so their early placements can still form strong
near-spokes.

Phi has the continued fraction:

```text
phi = [1; 1, 1, 1, ...]
```

Its reciprocal relatives inherit that slow approximation behavior. The nearby
rational approximants come from Fibonacci numbers:

```text
1/2, 2/5, 3/8, 5/13, 8/21, 13/34, ...
```

This is the mathematical reason Fibonacci families appear near the golden
turn. The turn resists simple rational capture, and its best approximants are
Fibonacci ratios.

Careful wording matters. ROOT-05 may say:

```text
The golden turn is unusually resistant to low-denominator rational
approximation because of its continued fraction.
```

ROOT-05 should not casually say:

```text
Plants choose the most irrational angle.
```

The second sentence is a biological and teleological claim. It needs a model,
mechanism, and source.

## 5. The Phyllotaxis Interface

Phyllotaxis studies the arrangement of plant organs around a stem or center.
The golden angle appears in serious phyllotaxis literature, but ROOT-04's gate
still applies.

ROOT-05 may claim:

```text
Golden-angle turns are used in phyllotaxis models and are relevant to some
observed plant arrangements.
```

ROOT-05 may not claim, without a later biology paper:

```text
The golden angle is the universal law of plant growth.
```

The bridge is therefore:

```text
phi -> golden angle -> repeated turn model -> measured plant arrangement ->
developmental mechanism
```

ROOT-05 covers only the first three steps. ROOT-06 should own the measured
plant and mechanism steps.

## 6. What This Adds to ROOT

ROOT-03 showed that `sqrt(5)` generates phi through a self-referential ratio.
ROOT-05 shows that phi generates a turn fraction:

```text
1 / phi^2
```

This is the first ROOT paper where a root-derived number becomes a rotation
rule. That opens a real path toward spirals without allowing visual analogy to
pretend it is proof.

## 7. Source Notes

ROOT-05 rests on these source classes:

- theorem: circle division and phi identities;
- model: rational and irrational rotation on a circle;
- approximation: Fibonacci convergents and continued fractions;
- phyllotaxis interface: plant-science sources used only for vocabulary and
  boundary conditions.

Publication should add a formal source for Diophantine approximation if the
"hard to approximate" section becomes central.

## 8. Review Notes

Must-fix before publication:

- add a rational-vs-golden turn comparison figure;
- cite a rigorous approximation source if using "most irrational";
- decide whether to keep phyllotaxis in this paper or move it entirely to
  ROOT-06;
- preserve ROOT-04's rejection rule for all plant examples.
