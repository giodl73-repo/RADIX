# Guarded-flip atomicity specification wave

WP-SQ-075 freezes the first unresolved atomic experiment promoted by the
Squarebit bright-spot sweep.

- [Specification](../../../specs/GUARDED-FLIP-ATOMICITY.md)
- [Work package](WORK-PACKAGE.md)
- [Role review](ROLE-REVIEW.md)

The owner comparison is the existing packed `AtomicU8` CAS loop against the
`AtomicSquarebit` wrapper, with stable-guard fetch-XOR and locked-pair controls.
Any one-step guarded primitive remains a hypothetical lower bound.
