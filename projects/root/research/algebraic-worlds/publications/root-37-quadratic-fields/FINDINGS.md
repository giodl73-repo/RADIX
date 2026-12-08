# ROOT-37 Findings

F-01. A square root adjoined to the rationals produces numbers of the form:

```text
a + b sqrt(d)
```

where `a` and `b` are rational.

F-02. Addition and subtraction stay in the same form by combining rational
parts and square-root parts separately.

F-03. Multiplication stays in the same form because:

```text
(a + b sqrt(d))(c + e sqrt(d)) = (ac + b e d) + (ae + bc)sqrt(d)
```

F-04. Division by a nonzero element uses conjugation:

```text
1 / (a + b sqrt(d)) = (a - b sqrt(d)) / (a^2 - d b^2)
```

when the denominator is nonzero.

F-05. The conjugate of `a + b sqrt(d)` is:

```text
a - b sqrt(d)
```

It switches the two roots of `t^2 - d`.

F-06. The norm is:

```text
N(a + b sqrt(d)) = (a + b sqrt(d))(a - b sqrt(d)) = a^2 - d b^2
```

F-07. `Q(i)` is the quadratic field `Q(sqrt(-1))`. Gaussian integer norms in
ROOT-27 through ROOT-32 are integer-lattice versions of this same conjugate
product idea.

## Boundaries

- B-01. ROOT-37 is an algebraic-structure draft, not a full course on algebraic
  number theory.
- B-02. ROOT-37 does not claim every radical expression belongs to a quadratic
  field.
- B-03. ROOT-37 does not rank real quadratic fields over imaginary quadratic
  fields.
- B-04. No symbolic, mystical, biological, medical, fertility, pregnancy,
  embryology, or developmental claim is made.

## Conclusion

Square roots open two-coordinate algebraic worlds. ROOT can now talk about
`sqrt(d)` not only as a geometric length, but as a generator of a field with
conjugation and norm.
