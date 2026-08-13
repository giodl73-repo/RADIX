# Squarebits as GF(4) Matrices

A Squarebit already has the exact cardinality needed for one element of
`GF(4)`. The important move is not to call every four-state value a field
element; it is to select a field interpretation explicitly when its algebra is
useful.

With `q=(x,y)` interpreted as `x + y*alpha`, addition is simply Squarebit XOR.
Multiplication adds a cross-axis coupling:

```text
rx = (x1 AND x2) XOR (y1 AND y2)
ry = (x1 AND y2) XOR (y1 AND x2) XOR (y1 AND y2)
```

This is a particularly interesting primitive candidate because one two-axis
cell holds a complete field symbol, while multiplication naturally mixes its
axes. Whether that coupling is cheaper than ordinary packed Boolean logic is a
hardware question, not a consequence of the notation.

## Why matrices matter

A `SquareGrid<C,R>` can be read as an `R x C` matrix of field symbols without
flattening the aggregate into one large integer. That gives both levels clear
jobs:

- local X/Y coordinates encode one `GF(4)` symbol;
- spatial row/column coordinates index matrix entries;
- matrix multiplication combines local field operations along a declared
  row-column dependency graph.

This is closer to the dimensional intuition than treating eight Squarebits as
one linear integer, but it remains only one algebra available on the grid.
Boolean bitplanes, complex integer lanes, evidence pairs, and spatial cellular
rules remain different typed modes.

## What it may be good for

Finite-field matrices are natural in error-correcting codes, erasure recovery,
and linear network coding. They also give us crisp experiments: every result
can be checked exhaustively at small sizes, and conventional packed, lookup,
bit-sliced, and SIMD implementations are obvious controls.

The underlying mathematics has deep prior art. Reed and Solomon's original
1960 coding paper develops polynomial codes over finite fields, and Li, Yeung,
and Cai's linear-network-coding formulation uses finite-field linear algebra.
Squarebit's research question is narrower: does exposing the two coordinates
of each symbol create a useful machine primitive or layout?

## First trace result

The reference implementation now compares three lowering strategies:

1. direct X/Y coefficients using four ANDs and three XORs;
2. factored X/Y coefficients using three ANDs and four XORs;
3. packed two-bit symbols using a sixteen-entry lookup.

The coefficient forms tie in binary-gate depth, so they are a Pareto trade
without device weights. Lookup latency is intentionally unspecified. Only a
later hardware-informed model may ask whether a native two-axis cell changes
the cost vector.

## Elimination result

Canonical reduced-row-echelon form is now implemented through typed field,
validated packed-LUT, and explicit X/Y coefficient backends. Every backend
agrees on all 4,096 two-by-three matrices; every result satisfies the RREF
structure and typed elimination is idempotent.

This supports a narrower conclusion than “Squarebits are less buggy.” Explicit
GF(4) makes the algorithm and its laws easier to state and exhaustively verify.
A conventional packed newtype can match its software state safety. The X/Y
lowering adds a separate architectural clue: inversion of any nonzero symbol
is `(x XOR y,y)`, requiring one coefficient XOR in the symbolic model.

## First erasure workload

The fixed generator

```text
[ 1  0     ]
[ 0  1     ]
[ 1  1     ]
[ 1  alpha ]
```

encodes two Squarebit field symbols into four. Every pair of rows has rank two,
so any two correct survivors recover the message. The reference verifies all
16 messages, all erasure masks, and all three arithmetic backends. It also
checks extra survivors and detects every single-symbol substitution when the
complete codeword is supplied.

This is the first concrete benefit of the field interpretation: the same
matrix and inverse laws used in the abstract model directly express useful
redundancy and recovery. It remains an established linear-code construction,
not evidence that Squarebit storage is physically more reliable or efficient.

## Primary sources

- Irving S. Reed and Gustave Solomon, “Polynomial Codes Over Certain Finite
  Fields” (1960): https://epubs.siam.org/doi/10.1137/0108018
- Shuo-Yen Robert Li, Raymond W. Yeung, and Ning Cai, “Linear Network Coding”
  (2003): https://pdos.csail.mit.edu/archive/decouto/papers/li03.pdf
