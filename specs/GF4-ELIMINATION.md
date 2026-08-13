# GF(4) Elimination and Verification Specification

Status: frozen for WP-SQ-018 specification review

## Question

Does explicit `GF(4)` algebra make Gaussian elimination easier to specify,
verify, or implement safely than manipulating an untyped two-bit encoding? The
first experiment compares three exact backends while holding the elimination
algorithm, pivot policy, and canonical output fixed.

This experiment can establish semantic simplification, type-safety properties,
exhaustive agreement, and symbolic work. It cannot measure human defect rate
or prove that physical Squarebit hardware is faster or less error-prone.

## Canonical algorithm

Input is an `R x C` matrix over `GF(4)`. Reduced-row-echelon form (RREF) is
computed from left to right:

1. Begin with pivot row zero.
2. For each column, select the first nonzero entry at or below the pivot row.
3. If none exists, continue to the next column.
4. Swap the selected row into the pivot row when necessary.
5. Multiply the complete pivot row by the pivot element's inverse.
6. For every other row with a nonzero entry in the pivot column, add that
   entry times the normalized pivot row to the complete target row.
7. Advance the pivot row; stop when every row has a pivot or columns end.

Subtraction equals addition in characteristic two. The result MUST include the
canonical RREF, rank, pivot columns, and an unweighted trace.

## Backends

### `TYPED-FIELD`

Storage is `Gf4`. Field addition, multiplication, and inversion use the
admitted scalar API. No claim is made about their lowering. The type has four
representable states and all four are valid field elements.

### `PACKED-LUT`

Storage is an ordinary packed `u8` constrained to values `0..=3`. Public input
MUST validate every symbol and reject the first invalid `(row,column,value)`.
Multiplication uses the 16-entry, 32-bit table; inversion uses a four-entry,
8-bit table. Addition is packed XOR.

A conventional validated two-bit newtype can remove the raw `u8` invalid-state
surface just as effectively as `Gf4`. Therefore type safety is evidence for
explicit algebraic types, not by itself a Squarebit hardware advantage.

### `XY-COEFFICIENT`

Storage is two validated Boolean coefficients. Multiplication uses the admitted
three-product formula. Addition uses two coefficient XORs. For a guaranteed
nonzero pivot,

```text
inverse(x,y) = (x XOR y, y)
```

so inversion charges one coefficient XOR. Calling this mapping on zero remains
invalid even though the Boolean formula has an output.

## Trace vector

The core elimination trace records:

- pivot searches and zero tests;
- row swaps;
- field inversions, multiplications, and additions;
- coefficient ANDs and XORs;
- packed XORs and table lookups;
- static lookup-table bits;
- logical symbol reads and writes.

All three backends follow identical control flow for equal mathematical input.
Normalization conversions used only to compare final results are outside the
core trace and MUST NOT be used for a performance claim. A later layout bakeoff
must report conversion and materialization separately.

## Correctness and verification

Every result MUST satisfy:

- pivot columns increase strictly;
- each pivot is one and is the only nonzero entry in its column;
- zero rows follow nonzero rows;
- applying RREF twice is idempotent;
- rank equals the number of pivots;
- all three backends return identical RREF, rank, pivots, and control-flow
  counts for the same input.

The initial suite MUST exhaust all 4,096 `2 x 3` matrices and include
deterministic rectangular, singular, zero, identity, row-swap, and invalid raw
input cases.

## “Less buggy” evidence boundary

The following are admissible observations:

- compile-time exclusion of algebra-mixing operations;
- count of invalid representable boundary states;
- typed dimension and address checks;
- exhaustive state-space coverage;
- independent backend agreement;
- algebraic invariants and mutation-test detection when a mutation tool is
  separately admitted.

Lines of code, subjective readability, or one defect discovered during
development MUST NOT be presented as a defect-rate measurement. A claim that
one representation produces fewer bugs requires a preregistered human study,
historical defect dataset, or mutation protocol with limitations stated.

## Admission gate

No elimination code is admitted until review confirms canonical pivot behavior,
complete-row operations, backend equivalence, nonzero inverse precondition,
invalid packed input handling, RREF invariants, exhaustive scope, and the
boundary between type safety and hardware claims.
