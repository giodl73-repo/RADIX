# ROOT-61 Draft: Q-Return Divisibility

## 1. The Last Local Gate

ROOT-60 reduced endpoint placement to:

```text
Q_k = 1 -> L divides k.
```

ROOT-61 proves that implication under the standard reduced complete-quotient
invariant.

## 2. The Invariant

For square-root complete quotients:

```text
alpha_k = (sqrt(D) + P_k) / Q_k
```

use the reduced-state invariant:

```text
0 < sqrt(D) - P_k < Q_k.
```

This is a standard complete-quotient fact. ROOT still needs final source
custody for it before publication.

## 3. Why Q Equals One Is Special

Assume:

```text
Q_k = 1.
```

Then:

```text
0 < sqrt(D) - P_k < 1.
```

So `P_k` is the integer immediately below `sqrt(D)`. Therefore:

```text
P_k = floor(sqrt(D)) = a0.
```

Thus:

```text
(P_k, Q_k) = (a0, 1).
```

This is exactly the period-return state.

## 4. Why Return Times Divide

The complete-quotient recurrence is deterministic: the same state produces the
same next state and the same future partial quotients.

Let `L` be the minimal positive return time to `(a0, 1)`. If another positive
return happens at time `k`, deterministic repetition means the return times
are spaced by copies of the same minimal cycle. Equivalently:

```text
L divides k.
```

This proves the Q-return divisibility gate.

## 5. Reverse Direction Assembled

Now combine the last three packets:

```text
ROOT-59: negative Pell solution -> convergent A_n / B_n
ROOT-60: negative-norm convergent -> Q_(n+1) = 1 and n + 1 odd
ROOT-61: Q_(n+1) = 1 -> L divides n + 1
```

Since `n + 1` is odd and `L` divides `n + 1`, `L` is odd.

So ROOT has the reverse direction structurally assembled:

```text
negative Pell solution -> odd period.
```

The theorem still needs final publication source custody for the complete-
quotient invariant and norm identity.

## Boundary

ROOT-61 is a conditional proof note. It closes the local Q-return gate under a
standard invariant, but it does not remove final citation/proof obligations for
complete quotients.

No symbolic, mystical, biological, medical, fertility, pregnancy, embryology,
or developmental claim is made.
