# GF(4) Lowering Bakeoff Specification

Status: frozen for WP-SQ-016 specification review

## Question

For one polynomial-basis `GF(4)` multiplication and for matrix products built
from it, what logical work is exposed by three exact conventional lowerings?
This wave compares symbolic traces only. It does not predict elapsed time,
energy, area, or a physical Squarebit advantage.

## Required models

All models receive and return the same packed field symbols from `specs/GF4.md`.

### `COEFFICIENT-DIRECT`

For `u=a+b*alpha` and `v=c+d*alpha`:

```text
p = a AND c
q = b AND d
r = a AND d
s = b AND c
x = p XOR q
y = r XOR s XOR q
```

Charge four coefficient ANDs and three coefficient XORs. With binary fan-in
gates and maximum output depth, charge depth three.

### `COEFFICIENT-THREE-PRODUCT`

```text
p = a AND c
q = b AND d
r = (a XOR b) AND (c XOR d)
x = p XOR q
y = r XOR p
```

Charge three coefficient ANDs and four coefficient XORs. With binary fan-in
gates and maximum output depth, charge depth three. This is a factorization of
the same established polynomial product, not a new field operation.

### `PACKED-LUT16`

Index a complete 4-by-4 multiplication table with the two packed operands.
Charge one table lookup and a 32-bit static table footprint. Lookup latency,
address generation, cache behavior, and physical table realization remain
unspecified and MUST NOT be equated with one Boolean-gate level.

## Field addition

Matrix accumulation uses characteristic-two field addition. Coefficient models
charge two coefficient XORs per field addition. The packed model charges one
packed XOR. These are different representation events and MUST remain in
different columns.

## Matrix trace

For an `R x C` matrix times a `C x K` matrix, the reference trace MUST report:

- `R*C*K` field multiplications;
- `R*K*(C-1)` field additions, initializing each accumulator with its first
  product rather than adding to zero;
- `2*R*C*K` input-symbol loads;
- `R*K` output-symbol stores;
- the lowering-specific Boolean or lookup counts above.

The binary-gate critical path for either coefficient model is multiplication
depth three followed by `C-1` sequential coefficient-XOR accumulation levels.
The initial reference deliberately does not model tree reductions, vector
width, parallel processing elements, cache traffic, or routing.

## Correctness controls

1. Every scalar lowering MUST agree with `Gf4::mul` for all 16 operand pairs.
2. Every matrix lowering MUST agree with `Gf4Matrix::multiply` on deterministic
   rectangular fixtures and exhaustive 2-by-2 matrices where feasible.
3. The two coefficient formulas MUST expose the declared exact operation
   counts; compiler optimization is outside the symbolic trace.
4. The lookup table MUST agree with the normative multiplication table.
5. Zero-sized matrices remain unconstructible through the public API.

## Interpretation rule

The direct and three-product coefficient models form a Pareto trade unless
device weights are supplied: the latter saves one AND and spends one XOR while
retaining the same binary-gate depth. The lookup model is incomparable until a
memory implementation and latency are declared. No model may be called faster,
smaller, or more efficient from this trace alone.

## Later controls

A performance wave MUST add ordinary compiler-generated packed arithmetic,
bit-slicing across many symbols, SIMD/vector lookup or shuffle methods,
established finite-field libraries, cache-aware matrices, and any proposed
native Squarebit primitive. Setup and layout conversion must be charged or
amortized over a declared reuse count.

## Admission gate

No lowering code is admitted until role review confirms formula equivalence,
counts, binary fan-in depth, matrix accumulation convention, lookup-table
boundary, and the prohibition on physical-performance inference.
