# GF(4) Squarebit Algebra Specification

Status: frozen for WP-SQ-014 specification review

## Scope

This mode interprets one Squarebit as one element of the four-element finite
field. It is established finite-field mathematics applied as an explicit
Squarebit type. It is not a claim that Squarebit invented GF(4), matrix
arithmetic, coding theory, or network coding.

The field is

\[
GF(4)=\mathbb F_2[\alpha]/(\alpha^2+\alpha+1),
\qquad \alpha^2=\alpha+1.
\]

## Representation

A field element is written `a + b*alpha`, where `a,b` are in `GF(2)`. The
Squarebit X coordinate is `a`; Y is `b`.

| Squarebit display | Packed value | GF(4) value |
|---|---:|---|
| `00` | 0 | `0` |
| `10` | 1 | `1` |
| `01` | 2 | `alpha` |
| `11` | 3 | `alpha + 1` |

Display order follows the existing `(x,y)` convention and therefore differs
from the usual most-significant-bit-first rendering of the packed integer.

## Scalar operations

Addition and subtraction are coordinatewise XOR:

\[
(a+b\alpha)+(c+d\alpha)=(a+c)+(b+d)\alpha.
\]

Multiplication reduces the polynomial product using
`alpha^2 = alpha + 1`:

\[
(a+b\alpha)(c+d\alpha)
=(ac+bd)+(ad+bc+bd)\alpha,
\]

where every coefficient operation is over `GF(2)`. The nonzero inverses are
`1^-1 = 1`, `alpha^-1 = alpha + 1`, and
`(alpha + 1)^-1 = alpha`. Division by zero is invalid.

The implementation MUST exhaustively verify closure, identities, inverses,
commutativity, associativity, and distributivity over all four values.

## Typed-mode boundary

Identical two-bit storage does not make these algebras interchangeable:

- `B^2` mode provides componentwise `AND`, `OR`, `XOR`, flips, and geometry;
- `GF(4)` mode provides field addition, multiplication, inversion, and linear
  algebra;
- `Z4` mode would provide integer arithmetic modulo four;
- complex mode interprets paired word lanes as real and imaginary integers.

Conversions between `DimBit<2>` and `Gf4` are exact representation changes
and MUST be explicit in the API. Boolean `OR`, ordering, carry, complex
multiplication, and spatial rotation are not GF(4) field operators.

## Matrices

`Gf4Matrix<C,R>` is an `R`-row, `C`-column matrix. It may be converted to and
from `SquareGrid<C,R>` cell-for-cell, but matrix algebra does not imply a
physical array, native neighbor links, systolic execution, or cheap routing.

For `A` of shape `R x C` and `B` of shape `C x K`, multiplication produces
`D` of shape `R x K`:

\[
D_{ij}=\sum_{k=0}^{C-1} A_{ik}B_{kj}
\]

with both operations in GF(4). Transpose, elementwise addition, identity,
matrix-vector multiplication, and matrix multiplication are initial
operations. Gaussian elimination and coding constructions require later work
packages with explicit rank, singularity, and decoding contracts.

## Controls and cost accounting

Every performance experiment MUST compare identical results against applicable
controls:

- a packed two-bit multiplication/addition lookup table;
- ordinary scalar polynomial-basis operations;
- bit-sliced X/Y Boolean planes;
- table, SIMD, or established finite-field libraries when applicable;
- matched row-major and topology-aware layouts with conversion charged.

Report field additions, field multiplications, XOR/AND operations after
lowering, table lookups, loads/stores, data movement, critical path, and layout
conversion separately. One field operation is not assumed to equal one native
instruction or one device operation.

## First workloads

1. Exhaustive scalar field laws and multiplication-table agreement.
2. Small matrix/vector and matrix/matrix fixtures.
3. Gaussian elimination and inversion over GF(4).
4. Generator and parity-check matrix examples.
5. Small erasure/recovery and linear network-coding examples.

Coding theory and network coding are established application areas for finite
fields. Candidate workloads test architectural fit only; they do not establish
novel mathematics or an advantage over packed binary hardware.

## Admission gate

No GF(4) code is admitted until role review confirms the polynomial basis,
display convention, exhaustive laws, algebra/type separation, matrix shapes,
strong controls, and prior-art boundary.
