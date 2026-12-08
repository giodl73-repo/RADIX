# WP-SQ-015: GF(4) matrix reference

## Objective

Implement the admitted GF(4) scalar and matrix specification in Rust and
verify its finite-field, matrix-shape, and SquareGrid-conversion invariants.

## In scope

- `Gf4` construction, constants, coefficients, addition, subtraction,
  multiplication, powers, inversion, and checked division;
- explicit exact conversion between `Gf4` and `DimBit<2>`;
- `Gf4Matrix<C,R>` construction, access, update, transpose, addition,
  identity, matrix/vector multiplication, and matrix/matrix multiplication;
- cell-for-cell conversion with `SquareGrid<C,R>`;
- exhaustive scalar and deterministic matrix tests.

## Out of scope

- Gaussian elimination, matrix inverse, codes, or network-coding workloads;
- trace or performance engine;
- SIMD, lookup-table, bit-sliced, ISA, circuit, or device implementation;
- novelty or advantage claims.

## Exit gate

- all scalar field laws pass exhaustively;
- matrix identities and rectangular shape rules pass;
- grid conversion preserves both local coefficients and spatial coordinates;
- strict Rust, repository, and role gates pass;
- no unresolved critical or major role finding.
