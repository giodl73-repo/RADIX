# ROOT-36 Findings

F-01. Doubling a unit cube asks for a cube with volume `2`. If its side length
is `x`, then:

```text
x^3 = 2
```

F-02. The required side length is `cuberoot(2)`.

F-03. The polynomial `t^3 - 2` has no rational root. By the rational root test,
the only possible rational roots are `1`, `-1`, `2`, and `-2`; none are roots.

F-04. Since `t^3 - 2` is cubic and has no rational root, it is irreducible over
the rationals. Therefore `cuberoot(2)` has degree `3` over `Q`.

F-05. ROOT-35's constructible-number boundary says straightedge-compass
constructible lengths live in towers whose total degree is a power of two.
Degree `3` cannot divide a power of two.

F-06. Therefore `cuberoot(2)` is not straightedge-compass constructible.

## Boundaries

- B-01. ROOT-36 is a theorem-boundary draft, not a complete historical account
  of the Delian problem.
- B-02. ROOT-36 does not claim that every cubic expression is nonconstructible.
- B-03. ROOT-36 does not say nonconstructible means less mathematical or less
  meaningful.
- B-04. No symbolic, mystical, biological, medical, fertility, pregnancy,
  embryology, or developmental claim is made.

## Conclusion

ROOT has its first sharp negative result. Square roots belong naturally to the
straightedge-compass world because they fit quadratic extensions. `cuberoot(2)`
does not fit that world, even though the geometric problem is simple to state.
