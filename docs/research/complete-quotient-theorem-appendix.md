# Complete-Quotient Theorem Appendix

Status: active theorem-support note
Owner packet: ROOT-64

## Purpose

This note records the theorem-support outcome of ROOT-64. ROOT now has one
notation layer for the complete-quotient machinery behind negative Pell.

## Core Notation

```text
A_n / B_n = nth convergent of sqrt(D)
P_k, Q_k = kth complete-quotient state
L = full repeated-block period length, including the closing 2a0
```

## Core Identity

```text
A_n^2 - D B_n^2 = (-1)^(n+1) Q_(n+1)
```

This identity is the mechanism connecting continued-fraction convergents to
Pell-style norm equations.

## Theorem Route

```text
L odd
-> endpoint convergent has norm -1
-> negative Pell has a solution

negative Pell solution
-> continued-fraction convergent
-> Q-return at an odd index
-> period length divides that odd index
-> L odd
```

## Status

ROOT-64 supports a publication rewrite of the negative Pell theorem, but it
does not by itself make the theorem public-ready. Before public release, ROOT
should check a stable textbook source for the detailed complete-quotient
algebra and period-return facts.

## Boundary

No symbolic, mystical, biological, medical, fertility, pregnancy, embryology,
or developmental claim is made.
