# Negative Pell Proof Appendix Ledger

Status: active proof ledger
Owner packet: ROOT-56

## Scope

This ledger converts the negative Pell parity thread from a source-custody map
into a proof-appendix plan with one locally derivable direction and one
externally gated direction.

The theorem target is:

```text
x^2 - D y^2 = -1 is solvable
iff
sqrt(D) has odd simple-continued-fraction period.
```

ROOT's period convention is:

```text
sqrt(D) = [a0; overline(a1, ..., a_(L-1), 2a0)]
```

Here `L` is the length of the full repeated block.

## Appendix Route

| Step | Statement | Current status | Source support |
|---|---|---|---|
| A | Complete quotients for `sqrt(D)` can be written as `(sqrt(D) + P_n) / Q_n`. | source-backed scaffold | Arxiv 2308.02742 Proposition 2.1; MathWorld formula check |
| B | Convergents satisfy `A_n^2 - D B_n^2 = (-1)^(n+1) Q_(n+1)`. | source-backed scaffold | Arxiv 2308.02742 Proposition 2.2; MathWorld formula check |
| C | At the end of the square-root period, the complete quotient returns with `Q_L = 1`. | internal scaffold, source-needed | ROOT-43; source target: complete-quotient textbook proof |
| D | Therefore the one-period endpoint satisfies `A_(L-1)^2 - D B_(L-1)^2 = (-1)^L`. | locally derivable after C | ROOT-52 plus Step B and Step C |
| E | If `L` is odd, the endpoint convergent gives a solution to `x^2 - D y^2 = -1`. | locally derivable after D | ROOT-52 |
| F | If a negative Pell solution exists, then `L` is odd. | externally gated theorem direction | Ikenaga theorem statement; Gawron-Kobos cites Stark Theorem 7.26 |

## Local Derivation

Assume Step C has been established for ROOT's complete-quotient indexing. Put
`n = L - 1` into the convergent norm identity:

```text
A_n^2 - D B_n^2 = (-1)^(n+1) Q_(n+1)
```

This gives:

```text
A_(L-1)^2 - D B_(L-1)^2 = (-1)^L Q_L
```

At period return, `Q_L = 1`, so:

```text
A_(L-1)^2 - D B_(L-1)^2 = (-1)^L
```

Thus:

```text
L odd -> A_(L-1)^2 - D B_(L-1)^2 = -1
```

That proves the seed-producing direction once the complete-quotient return is
source-backed.

## Reverse-Direction Gate

The reverse direction is not the same kind of local endpoint calculation. It
starts with an arbitrary integer solution:

```text
x^2 - D y^2 = -1
```

and must force the continued-fraction period length to be odd. ROOT can cite a
checked theorem statement for now, but a publication appendix should either:

1. cite a standard source that proves the equivalence in this convention; or
2. prove that any least positive negative-norm unit must occur at an odd
   continued-fraction endpoint.

## Indexing Warning

No appendix may cite a period-parity theorem without naming its period
convention. In particular, sources that display:

```text
sqrt(D) = [a0; a1, ..., ar, 2a0, ...]
```

may count `r` before the closing term. ROOT counts the whole repeated block, so
those criteria must be translated before use.

## Boundary

- This ledger is deeper than a table, but it is still not a final theorem
  proof.
- It makes no symbolic, mystical, biological, medical, fertility, pregnancy,
  embryology, or developmental claim.
- The current fixed point is precise: ROOT has a source-backed route for the
  endpoint direction and a named source gate for the reverse direction.
