# Negative Pell Least-Unit Reverse Route

Status: active proof-route scaffold
Owner packet: ROOT-58

## Scope

ROOT-57 left the Stark theorem text unchecked. ROOT-58 therefore opens the
internal alternative: a least-unit route for the reverse direction

```text
negative Pell solution -> odd period.
```

This document is not the finished proof. It is a pressure map for the proof
that ROOT needs for a self-contained proof. ROOT-67/68 later added direct
peer-reviewed support through Mollin/Srinivasan, but ROOT-69 should still
complete the internal logic.

## Reverse-Direction Target

Assume `D` is a nonsquare positive integer and:

```text
x^2 - D y^2 = -1
```

has an integer solution with `x > 0`, `y > 0`. The target conclusion is:

```text
the period length L of sqrt(D) is odd.
```

ROOT's period convention remains:

```text
sqrt(D) = [a0; overline(a1, ..., a_(L-1), 2a0)]
```

## Least-Unit Strategy

Choose the least positive solution by the size of:

```text
x + y sqrt(D)
```

Then try to prove that this least negative-norm unit must appear as a
continued-fraction convergent. If it appears at the one-period endpoint, the
endpoint norm identity forces:

```text
-1 = (-1)^L
```

and therefore `L` is odd.

## Lemma Ledger

| Lemma | Role | ROOT status |
|---|---|---|
| Least negative-norm solution exists when negative Pell is solvable. | Gives a minimal unit to study. | elementary well-ordering scaffold |
| Least solution is a strong rational approximation to `sqrt(D)`. | Connects Diophantine solution to approximation theory. | proof-needed |
| Strong approximations of this size are continued-fraction convergents. | Pulls arbitrary solution into the convergent sequence. | source-needed |
| The relevant convergent must align with a period endpoint. | Connects the least negative unit to period structure. | proof-needed |
| Endpoint norm is `(-1)^L`. | Converts the solution sign into parity. | source-backed scaffold from ROOT-56 |

## Approximation Pressure

From:

```text
x^2 - D y^2 = -1
```

we get:

```text
(x - y sqrt(D))(x + y sqrt(D)) = -1
```

so:

```text
|sqrt(D) - x / y| = 1 / (y(x + y sqrt(D)))
```

This is very small. The missing proof step is to place it below a standard
continued-fraction threshold that guarantees `x / y` is a convergent.

## Period-Endpoint Pressure

Showing that `x / y` is a convergent is not enough. The proof must still show
that the least negative-norm unit lands at an odd period endpoint rather than
some unrelated convergent position.

This is the real bridge:

```text
least negative unit
-> continued-fraction convergent
-> period endpoint
-> endpoint norm (-1)^L
-> L odd
```

## Source Needs

At ROOT-58, ROOT needed sources or full internal proofs for:

1. the convergent criterion from strong approximation;
2. the theorem that Pell minima occur at continued-fraction endpoints;
3. the relation between least negative-norm unit and odd period endpoint;
4. period-index translation against ROOT's `L` convention.

ROOT-67/68 later provide direct peer-reviewed support. These items remain
active because ROOT now wants internal proof completion before public-release-
ready status.

## Boundary

- This route does not by itself prove the reverse direction.
- It feeds the ROOT-69 proof-completion pass.
- It makes no symbolic, mystical, biological, medical, fertility, pregnancy,
  embryology, or developmental claim.
