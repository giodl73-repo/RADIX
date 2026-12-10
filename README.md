# RADIX

What can a representation make easier to compute or easier to see? RADIX
brings that question to mathematics, computing, and physical systems. Each
project keeps its own experiment, evidence, and limits.

[![CONTOUR diagram showing lower and higher regions of a scalar field separated by a chosen level](projects/contour/concepts/figures/figure-c01-anatomy-of-contour.svg)](projects/contour/)

*CONTOUR asks what a boundary means in a physical field, and what assumptions
go into drawing it. The image opens the CONTOUR project.*

## Inspect a memory experiment

[MISER](projects/miser/) asks how much memory different layouts use for the
same workload. Open the [retained sparse-data report](projects/miser/evidence/exp001-sparse-windows-001.json)
to see the allocation and timing measurements alongside a digest of the
workload result. From the RADIX root, check the saved report:

```sh
cargo run --locked --manifest-path projects/miser/Cargo.toml -- validate-report projects/miser/evidence/exp001-sparse-windows-001.json
```

The [MISER guide](projects/miser/README.md) shows how to run an experiment and
inspect the resulting report. This sample compares native Rust allocations
for synthetic data.

## Explore the other research projects

[ROOT](projects/root/) works on radicals and generative geometry.
[OXIGEN](projects/oxigen/) explores checked semantics for Rust. [SQUAREBIT](projects/squarebit/) explores four-state cells whose two coordinates can be read and changed separately. The
[project catalog](projects/README.md) links each experiment to its source,
and the [CONTOUR concepts](projects/contour/concepts/) explain the illustrated model.

[Project integration](PROJECT_INTEGRATION.md) · [Review roles](.roles/ROLE.md) · [License and source rights](LICENSE.md)

## Licensing

Destination-owned software is MIT. Original destination content uses CC BY-NC 4.0. Imported projects and data retain their own terms. See the [scoped license notice](LICENSE.md).
