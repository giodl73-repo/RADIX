# Foundations

## State space

An `n`-dimensional bit is a vector

\[
q=(q_0,q_1,\ldots,q_{n-1})\in B^n,\qquad B=\{0,1\}.
\]

It has `2^n` states. Its state graph is the `n`-dimensional hypercube `Q_n`:
two states are neighbors when they differ in exactly one coordinate.

For `n=2`:

```text
01 ------ 11
|          |
|          |
00 ------ 10
```

This is a product state space, not a scalar radix ladder. Four scalar levels
and two independent binary coordinates carry the same information, but they
can have different sensing, writing, transition, and gate costs.

## Axis flips

The primitive flip on axis `i` is

\[
F_i(q_0,\ldots,q_i,\ldots)=(q_0,\ldots,q_i\oplus1,\ldots).
\]

Each flip is an involution and different axis flips commute:

\[
F_i^2=I,\qquad F_iF_j=F_jF_i.
\]

The flips generate the additive group `(Z_2)^n`. For a Squarebit this is the
Klein four-group.

## Distance and transition cost

The natural distance is Hamming distance:

\[
d(a,b)=\sum_i(a_i\oplus b_i).
\]

It counts the minimum number of independent axis flips connecting two states.
Whether this predicts physical energy is an experimental question, not a
mathematical assumption.

## What is established and what is proposed

Established mathematics already represents an `n`-bit register as `B^n`.
Four-state memories and multivalued logic also predate this project.

The research proposition is narrower:

> Make the product geometry an exposed physical and architectural primitive,
> with independently addressable axes and native intra-cell transformations.

The project does not claim that four states contain more than two bits or that
hypercube notation alone improves computation.

