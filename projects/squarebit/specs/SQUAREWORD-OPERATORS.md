# Squareword Operator Specification

Status: frozen for WP-SQ-006A specification review

## Word layout

A `Squareword<N>` is

\[
((x_0,y_0),\ldots,(x_{N-1},y_{N-1}))\in(B^2)^N.
\]

Cell zero is least significant. Carry propagates from lower to higher cell
indices. A diagram MAY draw that direction to the right, but the normative
language is **toward increasing index** so layout does not change arithmetic.

The two lanes are

\[
X=\sum_i x_i2^i,\qquad Y=\sum_i y_i2^i.
\]

## Lane-local Boolean operators

| Operator | Result |
|---|---|
| `NOT.X` | `(~X, Y)` |
| `NOT.Y` | `(X, ~Y)` |
| `NOT.XY` | `(~X, ~Y)` |
| `XOR.X(mask)` | `(X xor mask, Y)` |
| `XOR.Y(mask)` | `(X, Y xor mask)` |

These are componentwise and require no carry.

## Lane-local arithmetic operators

All arithmetic is modulo `2^N` unless a checked or widening result is
explicitly requested.

| Operator | Result |
|---|---|
| `INC.X` | `(X + 1, Y)` |
| `INC.Y` | `(X, Y + 1)` |
| `ADD.X(A)` | `(X + A, Y)` |
| `ADD.Y(A)` | `(X, Y + A)` |
| `ADC.X(A, carry_in)` | X-lane sum plus `carry_out` |
| `ADC.Y(A, carry_in)` | Y-lane sum plus `carry_out` |
| `NEG.X` | `(-X, Y) = ((not X) + 1, Y)` |
| `NEG.Y` | `(X, -Y) = (X, (not Y) + 1)` |

`NEG.X` and `NEG.Y` are defined for two’s-complement lane interpretation.
Negating the most-negative signed value wraps in modular mode, reports
overflow in checked mode, and widens only in an explicitly wider mode.

## Parallel lane arithmetic

`ADD.XY(A, B)` computes `(X + A, Y + B)` with two independent carry chains.
An architecture MAY execute the chains concurrently. A benchmark MUST report
whether this is one instruction, two instructions, one or two physical carry
networks, and the resulting work and critical-path depth.

No carry crosses from X to Y in product-lane mode. A scalar base-4
interpretation uses different carry semantics and MUST have a separate type.

## Complex operators

For a signed or fixed-point complex interpretation `Z = X + iY`:

| Operator | Lane result |
|---|---|
| `CONJ` | `(X, -Y)` |
| `MUL.I` | `(-Y, X)` |
| `MUL.NEG_I` | `(Y, -X)` |
| `NEG.XY` | `(-X, -Y)` |

The Y lane is the coefficient of the imaginary basis `i`; it is not itself a
second imaginary unit. Canonical basis-term operators are:

| Canonical operator | Compact alias | Meaning |
|---|---|---|
| `MUL.I` | `MULTI` | multiply the whole `(X,Y)` value by `i`, yielding `(-Y,X)` |
| `FORM.XI` | `MULTXI` | form the pure-imaginary term `X*i`, yielding `(0,X)` |
| `FORM.YI` | `MULTYI` | form the existing imaginary term `Y*i`, yielding `(0,Y)` |
| `MUL.YI.I` | `MULTYII` | multiply `Y*i` by `i`, yielding `(-Y,0)` |

`MULTYI` therefore means “form Y times i”; it does not multiply the complete
complex value by `i`. `MULTI`/`MUL.I` is the whole-value rotation operator.

`MUL.I` is a lane exchange plus arithmetic negation, not a per-cell geometric
rotation. Its negated lane requires carry propagation. Complex addition is
`ADD.XY`; complex multiplication additionally requires cross-products and
sum/difference operations.

### General complex multiplication

For operands `A=(a,b)` and `B=(c,d)`, the proposed operator is

\[
\operatorname{CMUL}(A,B)=(ac-bd,\ ad+bc),
\]

which represents `(a + bi)(c + di)`.

The operator family is:

| Operator | Result |
|---|---|
| `CMUL(A,B)` | complex product `(ac-bd, ad+bc)` |
| `CMUL.CONJ(A,B)` | `A * conjugate(B) = (ac+bd, bc-ad)` |
| `CMAC(acc,A,B)` | `acc + CMUL(A,B)` with one declared rounding point |
| `CMSUB(acc,A,B)` | `acc - CMUL(A,B)` with one declared rounding point |
| `CSQUARE(A)` | `(a^2-b^2, 2ab)` |
| `NORM2(A)` | scalar `a^2+b^2` in an explicitly typed result |

Two lowerings MUST be evaluated:

1. **Direct:** four real multiplications plus one addition and one subtraction.
2. **Gauss:** `p=ac`, `q=bd`, `r=(a+b)(c+d)`, then
   `real=p-q` and `imag=r-p-q`; this uses three real multiplications and more
   additions, wider intermediates, and potentially different error behavior.

Neither lowering is universally cheaper. Benchmarks MUST count multiplier
count, add/subtract count, critical depth, intermediate width, routing,
rounding, and overflow.

### Width and numeric modes

An `N`-bit lane product needs up to `2N` product bits, and combining products
may require an additional guard bit. Every complex multiply MUST select one:

- `WRAPPING<N>`: reduce each output lane modulo `2^N`;
- `CHECKED<N>`: report overflow without publishing a partial result;
- `SATURATING<N>`: clamp under explicitly signed or unsigned rules;
- `WIDENING<2N+1>`: retain sufficient intermediate and output width;
- `FIXED<Q>`: declare scale, rounding, saturation, and guard bits.

The real and imaginary results MUST share one declared publication rule. An
atomic publication of both lanes is a separate `ATOMIC.CMUL` contract.

## Implementation classes

Each result MUST name its implementation:

1. `EMULATED`: ordinary binary instructions implement the operator;
2. `IDEAL-WORD`: the cost model treats it as a proposed Squareword primitive;
3. `CIRCUIT`: a specified carry network and gate-level implementation exists;
4. `MEASURED`: a characterized implementation provides physical results.

Calling an operator “native” requires at least `CIRCUIT` evidence and complete
accounting of carry, routing, sensing, and writeback.

## Depth and carry

A ripple implementation has linear worst-case carry depth in `N`. A prefix or
carry-lookahead implementation may reduce depth while increasing wiring and
gate cost. Benchmarks MUST report work, depth, and area assumptions separately.
The notation `NEG.X` does not make carry free.

## Atomicity

An operator and an atomic operator are different contracts. `NEG.X` may be a
combinational or multi-step transformation. `ATOMIC.NEG.X` additionally
requires one linearization point for the entire `Squareword<N>` and MUST be
compared with an ordinary atomic word read-modify-write or CAS loop of at least
`2N` bits.

Per-cell atomicity does not imply word atomicity, even when all cells receive
the same operator request.
