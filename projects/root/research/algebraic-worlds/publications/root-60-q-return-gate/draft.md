# ROOT-60 Draft: Q-Return Gate

## 1. The Endpoint Gate Gets Smaller

ROOT-59 proved:

```text
negative Pell solution -> convergent of sqrt(D).
```

ROOT-60 asks what remains after that. The answer is sharper than "endpoint
placement." A negative-norm convergent forces the next complete-quotient
denominator to be `1`.

## 2. Use the Norm Identity

For convergents `A_n / B_n` of `sqrt(D)`, ROOT-56 recorded:

```text
A_n^2 - D B_n^2 = (-1)^(n+1) Q_(n+1).
```

If this convergent is a negative Pell solution, then:

```text
A_n^2 - D B_n^2 = -1.
```

Comparing the two equations gives:

```text
(-1)^(n+1) Q_(n+1) = -1.
```

Since `Q_(n+1)` is positive, this forces:

```text
Q_(n+1) = 1
n + 1 is odd
```

## 3. The Remaining Lemma

Now the endpoint gate is exactly:

```text
Q_k = 1 -> L divides k.
```

In words: the complete-quotient denominator `Q` returns to `1` only at
period-return indices.

If that lemma is proved, then:

```text
negative Pell solution
-> convergent A_n / B_n
-> Q_(n+1) = 1
-> L divides n + 1
-> n + 1 is odd
-> L is odd
```

That would finish the reverse direction.

## 4. What ROOT Learned

The hard part is no longer vague. ROOT does not need a general mystery called
"endpoint placement." It needs the square-root complete-quotient return
criterion:

```text
Q = 1 marks the period boundary.
```

This is a much smaller target for the next proof pass.

## Boundary

ROOT-60 does not prove the return-divisibility lemma. It narrows the remaining
negative Pell proof work to that lemma.

No symbolic, mystical, biological, medical, fertility, pregnancy, embryology,
or developmental claim is made.
