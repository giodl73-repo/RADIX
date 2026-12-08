# Sample Module: The Root Inside Phi

Status: buyer-facing sample
Source paper: `research/root-atlas/publications/root-03-root-inside-phi/`
Packet: `Roots, Phi, and Form`

## Teaching Promise

Phi is often sold as a rumor about beauty or nature. ROOT starts with the
equation.

This sample module teaches:

1. solve `x^2 = x + 1`;
2. show why `sqrt(5)` appears inside phi;
3. connect the equation to a self-similar segment;
4. keep Fibonacci and natural-form claims behind a boundary.

## Core Diagrams

![Extreme and mean ratio segment](../../../research/root-atlas/publications/root-03-root-inside-phi/figures/extreme-mean-ratio.svg)

![Pentagon diagonal ratio](../../../research/root-atlas/publications/root-03-root-inside-phi/figures/pentagon-diagonal-ratio.svg)

## Script

Start with the equation:

```text
x^2 = x + 1
```

Move all terms to one side:

```text
x^2 - x - 1 = 0
```

Use the quadratic formula:

```text
x = (1 +/- sqrt(5)) / 2
```

The positive root is phi:

```text
phi = (1 + sqrt(5)) / 2
```

The key claim is not that phi is magical. The key claim is that `sqrt(5)`
appears when a ratio is required to reproduce its own relation between whole
and parts.

## Segment Check

For a line cut in extreme and mean ratio:

```text
(a + b) / a = a / b
```

Normalize `b = 1` and call `a = x`.

```text
(x + 1) / x = x
x + 1 = x^2
```

The segment gives the same equation as the algebra.

## Claim Boundaries

| Sentence | Claim class | Safe use |
|---|---|---|
| `phi = (1 + sqrt(5)) / 2`. | theorem | Teach with the quadratic formula. |
| Phi solves `x = 1 + 1/x`. | theorem | Use for fixed-point and recurrence discussion. |
| Euclid describes extreme and mean ratio. | cited source claim | Cite Euclid's vocabulary, not modern branding. |
| Fibonacci ratios approach phi. | theorem | Use as recurrence, not nature proof. |
| Phi explains all beauty or growth. | unsafe claim | Do not use. |

## Why This Works for a Packet

This module is the sales hinge. It lets ROOT discuss beauty, proportion, and
fivefold form without surrendering to golden-ratio mythology.

The packet can say:

```text
First the equation. Then the construction. Then the interpretation.
```

That is the ROOT value proposition in one sentence.

## Sources

1. Euclid, `Elements`, Book VI, Definition 3, Joyce edition:
   https://aleph0.clarku.edu/~djoyce/elements/bookVI/defVI3.html
2. Euclid, `Elements`, Book VI, Proposition 30, Joyce edition:
   https://aleph0.clarku.edu/~djoyce/java/elements/bookVI/propVI30.html
3. MacTutor History of Mathematics, `Golden ratio`:
   https://mathshistory.st-andrews.ac.uk/HistTopics/Golden_ratio/
4. NRICH, `The Golden Ratio, Fibonacci Numbers and Continued Fractions`:
   https://nrich.maths.org/articles/golden-ratio-fibonacci-numbers-and-continued-fractions
