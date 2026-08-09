# Squarebit

**Four states. Two dimensions. One cell.**

Squarebit is an executable research project for **Dimensional Bit Computing**:
information cells whose states are vertices of a Boolean hypercube.

```text
Bit        B^1   2 states
Squarebit  B^2   4 states
Cubebit    B^3   8 states
Hyperbit   B^n   2^n states
```

The first concrete architecture is the Squarebit

\[
q=(x,y)\in\{0,1\}^2,
\]

with the four states `00`, `10`, `01`, and `11`. The coordinates are treated
as independently readable and writable dimensions rather than four ordered
levels on one scalar axis.

## Why investigate it?

A Squarebit contains exactly two bits of information; it does not evade
information theory. Its possible advantage is architectural and physical:

- two robust binary decisions instead of four closely spaced scalar levels;
- independent partial writes to either dimension;
- componentwise gates acting on both dimensions in parallel;
- native axis operations such as flip, swap, rotation, and controlled flip;
- local encodings such as value/status, payload/control, or truth/evidence;
- hypercube geometry that makes adjacency and transition cost explicit.

The project will compare Squarebits against both two ordinary binary cells and
one scalar four-level cell. A benefit counts only when it survives read/write
circuitry, error, energy, area, latency, and cross-talk.

## Initial model

The Rust reference implementation provides:

- const-generic `DimBit` values from `B^1` through `B^128`;
- componentwise `AND`, `OR`, and `XOR`;
- full and per-axis complement;
- axis permutation and controlled flip;
- Squarebit quarter-turn rotation;
- Hamming distance and Gray traversal.

```rust
use squarebit::DimBit;

let q = DimBit::<2>::new(0b01)?; // coordinates (1, 0)

assert_eq!(q.flip(1)?, DimBit::<2>::new(0b11)?);
assert_eq!(q.rotate_right(), DimBit::<2>::new(0b00)?);
assert_eq!(q ^ DimBit::<2>::new(0b10)?, DimBit::<2>::new(0b11)?);
# Ok::<(), squarebit::DimBitError>(())
```

Coordinate zero is the least-significant coordinate when converting to an
integer: `(x, y, z)` represents `x + 2y + 4z`.

## Documents

- [Foundations](docs/FOUNDATIONS.md)
- [Gate algebra](docs/GATES.md)
- [Research program](docs/RESEARCH-PROGRAM.md)
- [Formation and historical leads](docs/RESEARCH-LEADS.md)

## Run the tests

```powershell
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
```

## Naming

- **Squarebit** is the repository and the two-dimensional cell.
- **Dimensional Bit Computing** is the general theory.
- **Dimbit** is acceptable shorthand for an arbitrary-dimensional value.
- **Quadrant Computing** is the proposed Squarebit architecture.

`Shapebit` is broader but hides the independent-axis requirement. `Spacebit`
suggests physical space or aerospace. Squarebit plus Dimensional Bit Computing
keeps both the memorable object and the extensible theory.
