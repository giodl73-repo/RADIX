# Phyllotaxis Without Myth

Status: working draft
Paper ID: ROOT-06
Claim stage: role-reviewed draft, not publication-ready

## Abstract

Phyllotaxis is where ROOT first lets plants enter the room. The entry is
strict. A visible plant spiral is an observation. A Fibonacci parastichy pair
is a measurement claim. A golden-angle turn is a model. Auxin/PIN dynamics are
a biological mechanism. Cultural meaning is interpretation.

Those claims can support one another, but they are not interchangeable.
ROOT-06 exists to keep them apart.

## 1. Definitions

Phyllotaxis is the arrangement of plant organs: leaves around a stem, scales on
a cone, florets in a head, or primordia at a shoot apical meristem. ROOT uses
the term only when the plant organ and context are named.

A parastichy is a visually traceable spiral family in an arrangement. In many
spiral phyllotactic patterns, clockwise and counterclockwise parastichy counts
are consecutive Fibonacci numbers or related Fibonacci values.

A divergence angle is the angle between successive organs or primordia in the
generative sequence. ROOT-05 derived the golden angle as the smaller angle:

```text
360 / phi^2 ~= 137.5 degrees
```

These definitions already show the danger. Parastichy count and divergence
angle are not the same measurement. A photograph may show spiral families
without revealing the developmental order of primordia.

## 2. The Claim Split

ROOT-04 gave the general natural-form gate. ROOT-06 makes the plant-specific
version:

![Phyllotaxis claim split](figures/phyllotaxis-claim-split.svg)

| Layer | Question | Failure mode |
|---|---|---|
| Observation | What plant structure is visible? | Treating a nice image as evidence by itself. |
| Measurement | What was counted or measured? | Counting ambiguous spirals with no uncertainty. |
| Model | What rule generates a similar pattern? | Treating model output as biological cause. |
| Mechanism | What developmental process is involved? | Replacing biology with geometry. |
| Interpretation | What meaning is being added? | Turning resemblance into symbolism. |

This table is the paper's core discipline. It lets ROOT say yes to real
phyllotaxis while saying no to vague phi mythology.

## 3. What Fibonacci Counts Mean

If a sunflower head is described as having `34` spirals one way and `55` the
other way, the claim is a parastichy-count claim. It says something about
visible spiral families in that specimen or image.

It does not automatically say:

- the divergence angle was measured;
- the plant used exactly the golden angle;
- the same pattern occurs throughout development;
- the mechanism is known from the photograph;
- all plants behave this way.

Fibonacci counts are meaningful, but they sit at the measurement layer.
ROOT should treat them as evidence only when the count method and object are
identified.

## 4. What Golden-Angle Models Mean

A repeated-turn model can place successive points by a fixed fraction of a
circle. If that fraction is `1 / phi^2`, the generated layout often shows
Fibonacci-related near-alignments. This is the bridge from ROOT-05.

That model can explain why Fibonacci families are mathematically plausible. It
does not by itself prove that a specific plant used the golden angle. It also
does not prove adaptive value, light-capture optimality, or transport
efficiency.

ROOT may say:

```text
A golden-angle generative model produces Fibonacci parastichy families.
```

ROOT may not say from the model alone:

```text
This plant grew this way because it was optimizing by phi.
```

The first is model language. The second is mechanism and function language.

## 5. What Mechanism Claims Need

Plant-development sources bring in a different vocabulary: shoot apical
meristem, primordia, organ initiation, auxin, PIN-mediated transport, local
inhibition, and self-organization.

These are not decorative biology words. They are the source standard for
mechanism claims. If ROOT says a plant pattern is caused by auxin dynamics,
then ROOT needs a biology source that actually supports that mechanism in the
specified context.

The interesting result is that the biology is richer than the slogan. The
plant is not "using phi" in a simple conscious or symbolic sense. Developmental
systems create local conditions under which new organs emerge, and those
conditions can produce regular spacing patterns. Geometry describes part of the
pattern; biology explains part of the process.

## 6. Yin's Warning

Yin's 2022 caution is important enough to make a rule from it:

```text
Fibonacci spirals may not need golden-angle causation.
```

That does not mean Fibonacci phyllotaxis is false. It means ROOT should not
collapse visible spiral families into a single cause. Some patterns may be
well described by golden-angle models. Others may require different mechanisms,
developmental phases, or geometric constraints.

This keeps the research alive. A weaker claim is not a failed claim if it is
the true claim.

## 7. Measurement Checklist

Before ROOT accepts a measured phyllotaxis example, it needs:

- image or specimen provenance;
- plant species or best available context;
- named organ type;
- visible counting rule for each parastichy family;
- clockwise and counterclockwise counts;
- ambiguity or uncertainty note;
- whether divergence angle was measured directly or inferred;
- source for any mechanism claim;
- null fallback if the count is not Fibonacci.

The null fallback is essential. A non-Fibonacci pattern is not an error. It may
be alternate, whorled, transitional, distorted, fasciated, or governed by a
different developmental geometry.

## 8. Acceptable Wording

Accepted:

```text
This image appears to show parastichy counts near 34 and 55, pending source and
measurement review.
```

Accepted:

```text
Golden-angle models can generate Fibonacci parastichy families under stated
assumptions.
```

Accepted:

```text
Auxin/PIN-mediated organ initiation is one mechanism discussed in plant
development literature for phyllotactic patterning.
```

Rejected:

```text
This flower proves that nature follows phi.
```

Rejected:

```text
The golden ratio is the code of life.
```

ROOT-06 does not reduce wonder. It removes fake certainty so the real pattern
can be studied.

## 9. Source Notes

ROOT-06 rests on these source classes:

- history and review: Adler, Barabe, and Jean;
- model: Smith and related phyllotaxis models;
- mechanism: Vernoux, Sassi, Galvan-Ampudia, and auxin/PIN literature;
- caution: Yin 2022;
- internal gate: ROOT-04 and ROOT-05.

Social media may still seed questions. It may not validate a plant claim.

## 10. Review Notes

Must-fix before publication:

- add a real measured case study or keep the paper explicitly protocol-only;
- add an image/source license note for any specimen photograph;
- add a short glossary for primordium, meristem, parastichy, and divergence
  angle;
- decide whether ROOT-07 should be a sunflower/pinecone measurement notebook
  or a generated-model paper.
