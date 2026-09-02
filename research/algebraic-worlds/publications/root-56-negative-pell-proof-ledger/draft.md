# ROOT-56 Draft: Negative Pell Proof Ledger

## 1. What Got Deeper

ROOT-55 showed that source custody matters because period parity is convention
sensitive. ROOT-56 turns that custody into a proof ledger.

The theorem target is:

```text
x^2 - D y^2 = -1 is solvable iff sqrt(D) has odd period.
```

The important observation is that the two directions do not have equal proof
status inside ROOT.

## 2. The Endpoint Direction

Use the complete quotient and convergent notation:

```text
sqrt(D) = [a0; overline(a1, ..., a_(L-1), 2a0)]
```

The standard convergent identity is:

```text
A_n^2 - D B_n^2 = (-1)^(n+1) Q_(n+1)
```

At the one-period endpoint, put `n = L - 1`:

```text
A_(L-1)^2 - D B_(L-1)^2 = (-1)^L Q_L
```

The square-root period return gives:

```text
Q_L = 1
```

so:

```text
A_(L-1)^2 - D B_(L-1)^2 = (-1)^L
```

This is the seed-producing half. If `L` is odd, the endpoint convergent has
norm `-1` and therefore solves negative Pell.

## 3. The Reverse Direction

The reverse direction begins somewhere else:

```text
x^2 - D y^2 = -1
```

That pair `(x, y)` is not automatically the endpoint pair until a theorem pulls
it back into the continued-fraction structure. This is why even-period
nonexistence is not proved by noticing that one endpoint has norm `1`.

The required theorem says:

```text
negative Pell solution -> odd period
```

Ikenaga states this theorem directly. Gawron and Kobos use the same equivalence
and point to Stark's `An Introduction to Number Theory`, Theorem 7.26. ROOT
therefore has a stronger source trail, but the final publication appendix still
needs Stark checked directly or an internal proof written.

## 4. The Honest Appendix Shape

The appendix should have this structure:

```text
Definitions:
  D nonsquare, a0 floor sqrt(D), full period length L

Lemma 1:
  complete quotient recurrence and period return

Lemma 2:
  convergent norm identity

Proposition 1:
  odd L gives endpoint norm -1

Proposition 2:
  negative Pell solution forces odd L

Theorem:
  negative Pell is solvable iff L is odd
```

Only the first proposition is nearly local to ROOT's current machinery. The
second proposition remains the source gate.

## 5. Boundary

ROOT-56 does not say the theorem is now publication-ready. It says the proof
ledger is sharper: one half is an endpoint computation, the other half is the
global theorem dependency.

No symbolic, mystical, biological, medical, fertility, pregnancy, embryology,
or developmental claim is made.
