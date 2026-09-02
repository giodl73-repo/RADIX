# ROOT-54: Complete-Quotient Proof Route

Status: draft-started
Claim stage: proof-route scaffold, not publication-ready

## 1. Why This Route Comes Next

ROOT-48 stated the negative Pell parity theorem. ROOT-49 and ROOT-50 gave
sample evidence and a checker. ROOT-51 through ROOT-53 split the proof into
smaller pieces.

ROOT-54 now names the route from complete quotients to the full theorem:

```text
x^2 - D y^2 = -1 is solvable iff the period length of sqrt(D) is odd
```

This draft is not the proof. It is the dependency map for writing the proof.

## 2. Complete Quotient State

For nonsquare positive integer `D`, the square-root continued-fraction
algorithm can be tracked by:

```text
alpha_n = (sqrt(D) + P_n) / Q_n
```

with recurrence:

```text
a_n = floor((a0 + P_n) / Q_n)
P_next = a_n Q_n - P_n
Q_next = (D - P_next^2) / Q_n
```

ROOT-43 used this state machine to scaffold periodicity.

## 3. Status Map

![Complete quotient proof route](figures/complete-quotient-proof-route.svg)

The proof route is:

```text
complete quotient
-> finite states
-> period symmetry
-> endpoint sign
-> reverse direction
-> parity theorem
```

## 4. Lemma Ledger

| Lemma | Role | ROOT status |
|---|---|---|
| Complete quotient recurrence | Generates square-root CF states | scaffolded in ROOT-43 |
| Finite state return | Explains periodicity | scaffolded in ROOT-43 |
| Convergent recurrence | Generates `(p_n, q_n)` | scaffolded in ROOT-51 |
| Determinant identity | Controls adjacent convergents | scaffolded in ROOT-51 |
| Norm expression | Turns convergents into Pell candidates | scaffolded in ROOT-51 |
| Period endpoint sign | Gives `(-1)^L` at one-period endpoint | scaffolded in ROOT-52 |
| Odd-period seed direction | Produces negative Pell solution | scaffolded in ROOT-52 |
| Reverse direction | Shows any negative Pell solution forces odd period | source debt |
| Even-period nonexistence | Blocks every `-1` solution when `L` is even | source debt |

## 5. The Seed Direction

ROOT already has a plausible internal path for:

```text
L odd -> negative Pell has a solution
```

The route is:

```text
period endpoint has norm (-1)^L
L odd makes that norm -1
therefore the endpoint convergent supplies a seed
```

This is the constructive half of the theorem.

## 6. The Reverse Direction

The harder direction is:

```text
negative Pell solution -> L odd
```

That is the pressure point. It must connect an arbitrary integer solution:

```text
x^2 - D y^2 = -1
```

back to the continued-fraction period structure of `sqrt(D)`.

ROOT-53 already warned that endpoint norm `1` is not enough. ROOT-54 adds the
proof-route requirement: the reverse direction needs a standard theorem about
Pell solutions, convergents, and reduced complete quotients.

## 7. Proof Debt Checklist

Before ROOT can promote ROOT-48 from scaffold to proof, it needs:

1. a clean definition of reduced complete quotients;
2. a proof that the square-root period has the required symmetry;
3. a proof of the endpoint sign formula from complete quotients;
4. a proof that a negative Pell solution appears at the odd endpoint;
5. a proof that if a negative Pell solution exists, the period cannot be even;
6. citation alignment for every indexing convention.

## 8. Boundary

ROOT-54 does not say:

- the full parity theorem is proved;
- sample tables replace proof;
- every complete-quotient lemma has been checked;
- period symmetry carries symbolic meaning;
- parity or solvability encodes natural-form claims.

No biological, medical, fertility, pregnancy, embryology, or developmental
claim is made.

## 9. Publication Gate

Before publication, ROOT-54 needs:

- standard continued-fraction references;
- a line-by-line proof appendix;
- notation review against ROOT-43, ROOT-51, ROOT-52, and ROOT-53;
- decision whether the finished proof lives here or inside ROOT-48.

## 10. Next Move

ROOT can now continue by:

1. adding external source notes for the negative Pell theorem;
2. proving the complete-quotient endpoint sign formula;
3. expanding the generated table range;
4. building a real-quadratic unit table.
