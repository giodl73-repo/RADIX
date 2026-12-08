# Negative Pell Convergent Gate

Status: active proof note
Owner packet: ROOT-59

## Scope

ROOT-58 named two gates in the least-unit reverse route:

```text
convergent gate
endpoint gate
```

ROOT-59 closes the first gate. It proves that any positive integer solution of

```text
x^2 - D y^2 = -1
```

produces a continued-fraction convergent to `sqrt(D)`.

This does not close the full reverse direction. The remaining gate is endpoint
placement.

## Claim

Let `D` be a nonsquare integer with `D > 1`. If `x > 0`, `y > 0`, and:

```text
x^2 - D y^2 = -1
```

then the reduced fraction `x / y` is a convergent of the simple continued
fraction for `sqrt(D)`.

## Proof

First, `x` and `y` are coprime. If an integer `m > 1` divided both, then
`m^2` would divide `x^2 - D y^2`, but the value is `-1`.

Factor the norm equation:

```text
(x - y sqrt(D))(x + y sqrt(D)) = -1.
```

Because `x`, `y`, and `sqrt(D)` are positive, this gives:

```text
|sqrt(D) - x / y| = 1 / (y(x + y sqrt(D))).
```

It remains to compare this with Legendre's threshold.

For a positive solution, `x / y + sqrt(D) > 2`. Indeed, `D >= 2`. If `y = 1`,
then the only edge case is `D = 2`, `x = 1`, and `1 + sqrt(2) > 2`. If
`y >= 2`, then `x^2 = D y^2 - 1 >= 2y^2 - 1 > y^2`, so `x / y > 1`; hence
`x / y + sqrt(D) > 1 + sqrt(2) > 2`.

Therefore:

```text
y(x + y sqrt(D)) = y^2(x / y + sqrt(D)) > 2y^2
```

and so:

```text
|sqrt(D) - x / y| < 1 / (2y^2).
```

By Legendre's theorem on continued fractions, the reduced fraction `x / y` is
a convergent of `sqrt(D)`.

## What This Closes

ROOT can now replace:

```text
negative Pell solution -> strong approximation -> convergent gate
```

with:

```text
negative Pell solution -> convergent of sqrt(D)
```

## What Remains Open

The full reverse direction still needs:

```text
negative Pell convergent -> period endpoint -> odd period
```

This is the endpoint-placement gate. ROOT has not proved it here.

## Source Support

Legendre's theorem is supported by:

- Hancl and Nguyen's 2024 arXiv paper, which states the classical theorem and
  traces it to Legendre's 1830 text.
- Mathlib's formalized Legendre theorem documentation, which gives a checked
  formal statement that the `1/(2q^2)` inequality forces a convergent.

## Boundary

- This note closes only the convergent gate.
- It does not prove the negative Pell parity theorem.
- It makes no symbolic, mystical, biological, medical, fertility, pregnancy,
  embryology, or developmental claim.
