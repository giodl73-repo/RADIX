# State Dimension, Layout Dimension, and Algebra

## Three independent choices

Squarebit research must distinguish:

1. **Cell state dimension:** one cell has local coordinates `(x,y)` in `B^2`.
2. **Aggregate topology:** cells may form a line, rectangle, torus, graph, or
   another addressed neighborhood.
3. **Active algebra:** coordinates may be Boolean planes, integer lanes,
   complex components, spatial labels, or another typed mode.

Two-dimensional cell state does not force a two-dimensional physical layout.
A rectangular layout does not force complex arithmetic or two-dimensional
carry.

## Linear Squareword

The implemented `SquareWord<N>` is a line of `N` Squarebits:

\[
((x_0,y_0),\ldots,(x_{N-1},y_{N-1})).
\]

It is the `SquareGrid<N,1>` specialization. Independent X/Y arithmetic lanes
are useful, but carry follows one linear cell index. This is one architecture,
not the general dimensional-bit architecture.

## SquareGrid and SquareByte

A rectangular aggregate has local cell state `(x_{r,c},y_{r,c})`:

\[
\operatorname{SquareGrid}\langle W,H\rangle=(B^2)^{WH}\cong B^{2WH}.
\]

The X and Y coordinates form two Boolean planes over the same grid. Spatial
coordinates use `(row,column)` so they cannot be confused with local X/Y axes.

Four Squarebits arranged 2-by-2 contain exactly eight bits:

\[
\operatorname{SquareByte}=\operatorname{SquareGrid}\langle2,2\rangle\cong B^8.
\]

Eight Squarebits contain sixteen bits and need a chosen layout such as 2-by-4
or 4-by-2; they are not an eight-bit value.

## Operation families

### Cell-local

- componentwise Boolean gates;
- local X/Y flip, swap, rotation, and controlled flip;
- guarded atomic transition within one cell.

### Spatial

- row/column shift and reflection;
- transpose and grid rotation;
- neighborhood gather, reduction, stencil, and convolution;
- flood, frontier, wavefront, and prefix propagation;
- cellular-automaton, image-morphology, and bitboard transitions;
- row-major, column-major, Morton, or custom serialization.

Local-cell rotation and grid-location rotation are different operations.

## Carry

Carry is never inferred from a drawing. Arithmetic must choose independent row
carry, independent column carry, a serialized path, a wavefront dependency, or
an explicit carry-save/residue/redundant representation. Row-major carry is
valid, but it recovers a one-dimensional number and must be labeled that way.

## Atomicity

Cell atomicity covers one `(x,y)` pair. It does not imply atomic rows, tiles,
planes, or grids. Each larger atomic unit needs its own contract and matched
packed-word, lock, transaction, or multiword-CAS baseline.

## Research consequence

Search and comparison sort impose a total order and remain useful controls,
but they may erase topology. The primary topology suite instead tests grid
rotation/transpose, neighborhood logic, morphology, bitboards, stencils,
cellular automata, spatial prefix propagation, and matrix-style movement.
