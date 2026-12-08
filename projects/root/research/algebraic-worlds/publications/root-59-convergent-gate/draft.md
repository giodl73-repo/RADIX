# ROOT-59 Draft: Convergent Gate

## 1. The Gate

ROOT-58 said the reverse direction has two hard gates:

```text
negative Pell solution
-> convergent gate
-> endpoint gate
-> odd period
```

ROOT-59 closes the first one.

## 2. Start With a Solution

Let `D > 1` be nonsquare. Suppose:

```text
x^2 - D y^2 = -1
```

with `x > 0` and `y > 0`.

The fraction `x / y` is reduced. If an integer `m > 1` divided both `x` and
`y`, then `m^2` would divide `x^2 - D y^2`, impossible because that number is
`-1`.

## 3. The Error Is Tiny

Factor the equation:

```text
(x - y sqrt(D))(x + y sqrt(D)) = -1.
```

Dividing by `y` gives:

```text
|sqrt(D) - x / y| = 1 / (y(x + y sqrt(D))).
```

For positive solutions:

```text
x / y + sqrt(D) > 2.
```

The edge case `D = 2`, `y = 1` gives `x = 1`, so `1 + sqrt(2) > 2`. For
`y >= 2`, the relation `x^2 = D y^2 - 1` gives `x^2 > y^2`, hence `x / y > 1`,
and again `x / y + sqrt(D) > 2`.

Therefore:

```text
y(x + y sqrt(D)) = y^2(x / y + sqrt(D)) > 2y^2
```

and:

```text
|sqrt(D) - x / y| < 1 / (2y^2).
```

## 4. Legendre Closes the Gate

Legendre's theorem says that a reduced fraction `p / q` satisfying:

```text
|alpha - p / q| < 1 / (2q^2)
```

is a convergent of the continued fraction for `alpha`.

Apply that theorem with:

```text
alpha = sqrt(D)
p = x
q = y
```

Then `x / y` is a continued-fraction convergent of `sqrt(D)`.

## 5. What Remains

This is real progress, but it is not the whole reverse direction. ROOT has
proved:

```text
negative Pell solution -> convergent of sqrt(D)
```

The remaining gate is:

```text
negative Pell convergent -> period endpoint -> odd period
```

That is the next theorem pressure point.

## Boundary

ROOT-59 does not claim the negative Pell parity theorem is complete. It closes
the convergent gate and leaves endpoint placement open.

No symbolic, mystical, biological, medical, fertility, pregnancy, embryology,
or developmental claim is made.
