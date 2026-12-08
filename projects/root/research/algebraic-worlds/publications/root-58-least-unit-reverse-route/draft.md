# ROOT-58 Draft: Least-Unit Reverse Route

## 1. Why This Route Exists

ROOT-57 made an honest source audit: Stark's Theorem 7.26 is a credible target,
but ROOT has not directly checked the theorem text. ROOT-58 opens the fallback:
what would an internal proof of the reverse direction need?

The reverse direction is:

```text
negative Pell solution -> odd period.
```

## 2. Start With the Least Unit

Assume the negative Pell equation has a positive solution:

```text
x^2 - D y^2 = -1.
```

Among all positive solutions, choose the one minimizing:

```text
x + y sqrt(D).
```

This gives a least negative-norm unit. The proof route then asks whether this
least unit is forced to appear in the continued-fraction convergent ladder.

## 3. Approximation Pressure

The norm equation factors:

```text
(x - y sqrt(D))(x + y sqrt(D)) = -1.
```

Taking absolute values:

```text
|sqrt(D) - x / y| = 1 / (y(x + y sqrt(D))).
```

This is the doorway into continued fractions. It says the rational `x / y`
approximates `sqrt(D)` extremely well.

But this only creates pressure. ROOT still needs the standard theorem that
approximations this strong are convergents.

## 4. Convergent Is Not Enough

Suppose the least solution gives a convergent:

```text
x / y = A_n / B_n.
```

That still does not prove odd period. ROOT must place that convergent at the
period endpoint controlled by:

```text
A_(L-1)^2 - D B_(L-1)^2 = (-1)^L.
```

The missing bridge is:

```text
least negative-norm unit -> period endpoint convergent.
```

That bridge is the hard part of the internal proof.

## 5. The Finished Shape Would Be

If ROOT can prove the missing lemmas, the reverse direction will read:

```text
negative Pell solution exists
-> choose least negative-norm unit
-> it gives a best approximation
-> best approximation is a convergent
-> least negative unit occurs at a period endpoint
-> endpoint norm is (-1)^L
-> (-1)^L = -1
-> L is odd
```

This is the first internal route that looks like a proof rather than just a
source request.

## 6. Boundary

ROOT-58 does not close the theorem. It marks the exact missing lemmas.

No symbolic, mystical, biological, medical, fertility, pregnancy, embryology,
or developmental claim is made.
