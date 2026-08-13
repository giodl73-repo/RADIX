# Squarewords and Number Interpretations

## Raw state

Eight Squarebits contain eight two-coordinate cells:

\[
W=((x_0,y_0),\ldots,(x_7,y_7))\in(B^2)^8\cong B^{16}.
\]

This is exactly 16 bits of information. The geometry does not choose a number
system automatically.

## Natural two-lane view

Collect corresponding axes into two eight-bit words:

\[
X=\sum_{i=0}^{7}x_i2^i,\qquad
Y=\sum_{i=0}^{7}y_i2^i.
\]

This makes an eight-cell Squareword naturally represent a pair `(X, Y)`. The
pair could mean coordinates, two predicate planes, value/status lanes, two
independent integers, or any other explicitly typed pair.

## Complex-number view

Yes: with a declared numeric interpretation, the pair can represent

\[
Z=X+iY.
\]

For signed eight-bit two’s-complement lanes, it is a Gaussian-integer point
with each component in `-128..=127`. Fixed-point or floating encodings require
their own scale and exceptional-value rules.

The geometry is suggestive but not free arithmetic:

- complex addition uses independent X- and Y-lane addition, including carry
  along each lane;
- complex multiplication requires `ac-bd` and `ad+bc`, coupling the lanes;
- multiplication by `i` maps `(X,Y)` to `(-Y,X)`;
- per-cell quarter rotation gives a bitwise complement-and-swap pattern, not
  two’s-complement negation, because `-Y` requires `not Y + 1`.

That missing carry can be offered explicitly at the word layer. `NEG.X` and
`NEG.Y` combine lane complement with increment; `ADD.XY` uses two independent
carry chains; and `MUL.I` becomes lane exchange plus `NEG` on the new X lane.
Their normative contracts are in `specs/SQUAREWORD-OPERATORS.md`.

Complex arithmetic is therefore a strong benchmark candidate, not an identity
we may assume from the diagram.

The proposed general operator is

\[
\operatorname{CMUL}((a,b),(c,d))=(ac-bd,ad+bc).
\]

It has direct four-real-multiply and Gauss three-real-multiply lowerings. A
Squarebit architecture may propose a fused `CMUL` or `CMAC`, but it is called
native only after its multipliers, cross-lane routing, intermediate widths,
rounding, and writeback are specified.

Under the canonical notation `Z=X+Yi`, Y is the imaginary coefficient.
`MUL.I` (`MULTI`) rotates the whole value to `(-Y,X)`; `FORM.XI` (`MULTXI`)
forms the term `Xi`; and `FORM.YI` (`MULTYI`) forms the term `Yi` without
claiming a second multiplication of the complete value.

## Base-4 scalar view

Define each cell as a digit `d_i=x_i+2y_i`. Then

\[
U=\sum_{i=0}^{7}d_i4^i
\]

ranges from `0` through `65535`. This is an eight-digit base-4 encoding of one
unsigned 16-bit integer. Carries couple axes and cells, so it is a separate
scalar-radix mode rather than componentwise `B^16` logic.

## Other valid views

- sixteen independent Boolean flags;
- eight independent four-state symbols;
- a pair of signed or unsigned eight-bit lanes;
- interleaved coordinates such as Morton-style spatial bits;
- compact states for eight independent finite-state machines.

Every API and experiment must name the active view. Equal storage capacity
does not make the operations of these views interchangeable.

## Tagged quantity view

In `WORD_DESCRIPTOR` mode, X is a numeric payload and the complete Y lane is a
descriptor identifier. The descriptor may select quantity kind, SI dimension,
unit conversion, numeric encoding, source, and quality policy. Compatibility
and conversion are specified in `specs/TAGGED-QUANTITIES.md`; they are not
ordinary Y-lane integer arithmetic.

## Atomicity boundary

Atomicity of each `(x_i,y_i)` cell guarantees eight separate atomic units. It
does not guarantee an atomic read or update of all 16 coordinates. A proposed
`Squareword<8>` atomic operation needs its own hardware contract,
linearizability tests, and comparison with an ordinary atomic 16-bit or wider
word.
