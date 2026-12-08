# ROOT-59 Findings

F-01. A negative Pell solution always gives a reduced fraction:

```text
gcd(x, y) = 1
```

because any common divisor would divide `-1`.

F-02. The norm equation gives the exact approximation identity:

```text
|sqrt(D) - x / y| = 1 / (y(x + y sqrt(D))).
```

F-03. For every positive solution with nonsquare `D > 1`:

```text
x / y + sqrt(D) > 2.
```

F-04. Therefore:

```text
|sqrt(D) - x / y| < 1 / (2y^2).
```

F-05. Legendre's theorem applies, so `x / y` is a continued-fraction
convergent of `sqrt(D)`.

F-06. This closes the convergent gate named in ROOT-58.

F-07. The endpoint gate remains open:

```text
negative Pell convergent -> period endpoint -> odd period
```

## Boundaries

- B-01. ROOT-59 proves convergent status, not endpoint placement.
- B-02. It does not prove the full negative Pell period-parity theorem.
- B-03. The proof depends on Legendre's theorem, which remains cited rather
  than internally proved in ROOT.
- B-04. No symbolic, mystical, biological, medical, fertility, pregnancy,
  embryology, or developmental claim is made.

## Conclusion

ROOT has closed a real gate: negative Pell solutions are not arbitrary rational
approximations. They are continued-fraction convergents. The remaining reverse
theorem work is endpoint placement.
