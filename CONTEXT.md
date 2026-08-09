# Squarebit Context

Squarebit investigates **Dimensional Bit Computing**: making a Boolean product
state `B^n` an exposed cell and gate primitive rather than immediately
decomposing it into spatially separate binary cells.

## Working identity

- Repository: **Squarebit**
- General theory: **Dimensional Bit Computing**
- Two-dimensional architecture: **Quadrant Computing**
- Two-dimensional cell: **Squarebit**, `B^2`
- General value: **Dimbit**, `B^n`
- Tagline: **Four states. Two dimensions. One cell.**

## Core hypothesis

A cell with independently writable and readable binary dimensions may preserve
binary-like decision margins while providing denser state, partial writes,
parallel componentwise gates, and useful native cross-axis transformations.

This is not assumed to be better than two binary cells. It must win a declared
bakeoff after sensing, writing, peripherals, error correction, area, energy,
latency, endurance, drift, and cross-talk are counted.

## Frozen mathematical baseline

The first model is the Boolean product algebra `B^n`:

- state count: `2^n`;
- addition: componentwise XOR;
- meet and join: componentwise AND and OR;
- axis flips: commuting involutions;
- distance: Hamming distance;
- Squarebit geometry: the four vertices of `Q_2`.

`Z_4`, `GF(4)`, and evidence logics are separate typed modes, not silent
reinterpretations of the baseline.

## Evidence labels

Use these labels in research artifacts:

| Label | Meaning |
|---|---|
| `established` | Standard mathematics or independently documented prior art |
| `implemented` | Deterministic behavior in the versioned reference model |
| `simulated` | Result under declared numerical assumptions |
| `analogous` | Verified shared abstraction, not identity or mechanism |
| `hypothesized` | Falsifiable architectural or physical proposition |
| `unsupported` | Required evidence or dependency is absent |
| `falsified` | Failed a declared source, invariant, control, or benchmark |

## Validation

```powershell
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
python C:\src\tracker\repos\standards-protocols\roles\tools\check_roles.py .
git diff --check
```

## Active wave

`context/waves/2026-08-09-squarebit-foundation/README.md` governs the initial
foundation, role review, and reference-model admission.
