# Gate algebra

## Componentwise Boolean mode

For equal-dimensional values `a` and `b`, define

\[
(a\land b)_i=a_i\land b_i,
\]

and similarly for `OR` and `XOR`.

These operations inherit the coordinate algebra:

- `AND`, `OR`, and `XOR` are associative and commutative;
- `AND` and `OR` are idempotent;
- every value is its own additive inverse under `XOR`;
- `AND` and `OR` obey absorption and the Boolean distributive laws;
- `AND` distributes over `XOR`.

For a Squarebit, `00` is the bottom value and `11` is the top value. The states
`10` and `01` are incomparable in the Boolean-lattice order.

## Unary geometric gates

For `q=(x,y)`:

| Gate | Result |
|---|---|
| `FLIP.X` | `(x xor 1, y)` |
| `FLIP.Y` | `(x, y xor 1)` |
| `FLIP.XY` | `(x xor 1, y xor 1)` |
| `SWAP` | `(y, x)` |
| `ROT.R` | `(y, x xor 1)` |
| `ROT.L` | `(y xor 1, x)` |

Using Cartesian orientation (`x` right, `y` up), `ROT.R` follows the edge cycle

```text
00 -> 01 -> 11 -> 10 -> 00
```

and has order four. Flip and swap generate the eight symmetries of the square,
the dihedral group `D4`. These transformations preserve Hamming adjacency.

## Controlled intra-cell gates

The first coordinate can control a flip of the second:

\[
C_{0\to1}(x,y)=(x,y\oplus x).
\]

The reverse gate is

\[
C_{1\to0}(x,y)=(x\oplus y,y).
\]

These preserve the control coordinate and are reversible. They deliberately
couple dimensions; they are not componentwise operations.

## Alternative arithmetic modes

The same four labels can support different algebras. They must not be silently
mixed.

- `B^2`: independent Boolean dimensions; best for the primary hypothesis.
- `Z_4`: cyclic integer arithmetic with carries; axes are coupled.
- `GF(4)`: XOR addition plus field multiplication; useful for coding and error
  correction, with every nonzero element invertible.
- four-valued evidence logic: axes can record positive and negative support.

The first reference implementation freezes `B^n` semantics. Other modes will
be explicit modules rather than overloaded meanings.
