# Value, Type, Unit, and Source as Squarebit Dimensions

The Y lane can indeed tell us what the X-lane number means. For an eight-cell
Squareword, X can hold an eight-bit payload while Y holds an eight-bit
descriptor identifier. That is more expressive than one Boolean “type bit”:
the descriptor may point to unit, numeric encoding, source, quality, and
conversion policy.

The useful operation is then approximately:

```text
(value_a, descriptor_a) OP (value_b, descriptor_b)
    -> registry lookup
    -> compatibility decision
    -> checked conversion
    -> numeric operation
    -> (result_value, result_descriptor)
```

This could make several traditionally semi-atomic concerns explicit. A load
can retrieve value and interpretation together; a comparison can reject
incompatible quantities before looking at magnitudes; and conversion policy
can be selected without scattered unit-specific branches.

## Why Y cannot simply mean “the SI type”

SI dimensions form a seven-exponent vector, not a binary distinction. The
current BIPM SI Brochure uses base dimensions for time, length, mass, electric
current, thermodynamic temperature, amount of substance, and luminous
intensity. Derived quantities combine integer powers of these dimensions.

A registry key lets a finite Y lane name a richer immutable descriptor. That
record must distinguish at least:

- dimension from quantity kind;
- quantity kind from display unit;
- unit from source or provenance;
- absolute points from intervals;
- scale-only conversions from affine conversions;
- exact conversion from rounded conversion.

For example, metre and centimetre are compatible length units. Metre and
second are incompatible. Kelvin and degree Celsius have the same interval
magnitude, but a Celsius temperature point has an offset from the Kelvin scale;
temperature intervals do not use that point offset.

## What lookup can and cannot do

A registry lookup can return an exact rule such as “multiply by 100,” or “add
27315 centi-units.” General conversion still requires checked arithmetic,
range handling, and sometimes rounding. Only a small bounded numeric domain
can replace all arithmetic with a complete lookup table.

Source is orthogonal. Two measurements from different sensors can be converted
to the same unit, but combining their provenance requires a policy. A derived
result might name both sources, reject mixed sources, or deliberately preserve
one while recording the loss. Source tags do not make correlated measurements
independent.

## The architectural opportunity

The promising property is co-residence: value and descriptor can travel and
possibly update together. That can eliminate torn value/type pairs and make
conversion dispatch regular. But an N-bit value plus N-bit descriptor needs
atomicity across the whole 2N-bit word. Existing per-Squarebit atomicity is not
enough, and an ordinary atomic packed word is the mandatory baseline.

This is therefore more than representation—the tag changes which operations
are legal and how they are lowered—but the benefit comes from an explicit type
and registry architecture. Squarebit hardware must still demonstrate that it
implements that architecture better than conventional tagged values.

## Bounded reference result

The Rust reference maps a signed 32-bit payload to X and a 32-bit descriptor ID
to Y. Its initial immutable registry includes millimetres, centimetres, metres,
centikelvin and centidegree-Celsius points and intervals, two sources, and
bounded derived provenance.

Conversions are exact or fail: the code never rounds implicitly. Compatible
linear arithmetic selects a canonical exact scale, so `2 m + 50 cm` yields
`2500 mm`. `0.00 °C` converts to `273.15 K`; temperature-point offsets never
leak into interval arithmetic. Mixed sources must be rejected, preserved with
an explicit loss record, or combined into derived provenance. Persisted raw
words bind registry identity and version.

Reported significant digits can be another descriptor component, but they are
not a substitute for resolution or measurement uncertainty. The descriptor
algebra in `specs/DESCRIPTOR-ALGEBRA.md` therefore separates exact, reported,
measured, and unknown precision states and requires named propagation and
rounding policies.

## Standards sources

- BIPM, *The International System of Units (SI)*, 9th edition, version 4.01
  (June 2026): https://www.bipm.org/en/publications/si-brochure
- NIST, unit-conversion guidance and conversion-factor resources:
  https://www.nist.gov/pml/owm/metric-si/unit-conversion
