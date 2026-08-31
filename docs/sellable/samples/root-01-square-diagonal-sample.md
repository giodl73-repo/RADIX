# Sample Module: The Square Diagonal

Status: buyer-facing sample
Source paper: `research/root-atlas/publications/root-01-square-diagonal/`
Packet: `Roots, Phi, and Form`

## Teaching Promise

A square is one of the simplest shapes a learner can draw. Its diagonal already
forces a new kind of number into view.

This sample module shows how ROOT teaches the transition:

1. construct the diagonal;
2. compute its exact length;
3. prove no whole-number ratio names it exactly;
4. separate the theorem from approximation history and interpretation.

## Core Diagram

![Unit square diagonal construction](../../../research/root-atlas/publications/root-01-square-diagonal/figures/unit-square-diagonal.svg)

## Script

Start with a unit square. Each side has length `1`.

Draw a diagonal from one corner to the opposite corner. The diagonal is the
hypotenuse of a right triangle whose legs both have length `1`.

Using the modern algebraic form of the Pythagorean theorem:

```text
d^2 = 1^2 + 1^2
d^2 = 2
d = sqrt(2)
```

So the square constructs `sqrt(2)` before anyone writes a decimal.

The exact length is not:

```text
1.4142
```

That is an approximation. Useful, but not the object.

## Proof Sketch

Assume `sqrt(2) = a / b` in lowest terms.

Then:

```text
2 = a^2 / b^2
a^2 = 2b^2
```

So `a^2` is even, which means `a` is even. Write `a = 2k`.

```text
(2k)^2 = 2b^2
4k^2 = 2b^2
2k^2 = b^2
```

So `b^2` is even, which means `b` is even.

Now both `a` and `b` are even, contradicting the assumption that `a / b` was in
lowest terms. Therefore `sqrt(2)` is irrational.

## Claim Boundaries

| Sentence | Claim class | Safe use |
|---|---|---|
| The diagonal of a unit square has length `sqrt(2)`. | theorem / construction | Teach directly with the diagram. |
| `sqrt(2)` is irrational. | theorem | Teach with the parity proof. |
| Ancient sources used the same algebraic notation. | unsafe claim | Do not use. Euclid's language is geometric. |
| YBC 7289 records a strong approximation to `sqrt(2)`. | cited source claim | Use as approximation history, not proof. |
| The diagonal "broke ratio." | interpretation | Use as ROOT framing, not as an ancient quotation. |

## Why This Works for a Packet

This module gives the buyer the ROOT pattern in one page:

- draw the construction;
- name the exact object;
- prove the claim;
- show where history enters;
- label the interpretive phrase.

The result is visual enough for a workshop and rigorous enough for source-aware
education or design use.

## Sources

1. Euclid, `Elements`, Book I, Proposition 47, Joyce edition:
   https://aleph0.clarku.edu/~djoyce/elements/bookI/propI47.html
2. Euclid, `Elements`, Book X definitions, Joyce edition:
   https://aleph0.clarku.edu/~djoyce/elements/bookX/bookX.html
3. NYU Institute for the Study of the Ancient World, YBC 7289 exhibit:
   https://isaw.nyu.edu/exhibitions/before-pythagoras/items/ybc-7289/
4. Yale Peabody Museum object record, YPM BC 021354:
   https://collections.peabody.yale.edu/search/Record/YPM-BC-021354
