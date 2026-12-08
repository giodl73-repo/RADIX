# WP-SQ-013: SquareGrid geometry reference

## Objective

Implement rectangular Squarebit topology and prove the eight-bit capacity and
geometry invariants of `SquareByte = SquareGrid<2,2>`.

## In scope

- positive rectangular dimensions and checked cell access;
- conversion between cells and X/Y Boolean planes;
- row-major and column-major serialization;
- transpose, row/column reflection, and rectangular quarter rotation;
- local-cell and combined grid/cell rotation;
- componentwise Boolean grid operations;
- exhaustive 256-state SquareByte capacity and symmetry tests.

## Out of scope

- neighborhoods, boundary policies, stencils, or cellular automata;
- Morton serialization or physical placement;
- row/column/wavefront arithmetic and carry;
- tile or whole-grid atomicity;
- cost or performance claims.

## Exit gate

- all 256 SquareByte states are unique and report eight-bit capacity;
- transpose/reflection/rotation orders hold exhaustively;
- rectangular dimensions swap correctly under transpose and quarter rotation;
- local and spatial rotations remain observably distinct;
- strict Rust, repository, and role gates pass.
