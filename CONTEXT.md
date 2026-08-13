# Squarebit Context

Squarebit investigates **Dimensional Bit Computing**: making a Boolean product
state `B^n` an exposed cell and gate primitive rather than immediately
decomposing it into spatially separate binary cells. The research includes
multidimensional state, numeric and complex arithmetic, finite fields, spatial
topology, and tagged quantities as parallel interpretations and workloads.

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

`context/waves/2026-08-13-guarded-flip-atomicity-spec/README.md` now governs
WP-SQ-075, the bounded guarded-flip atomicity specification. WP-SQ-076 is the
next implementation gate. It must compare the existing packed `AtomicU8` CAS
owner and `AtomicSquarebit` wrapper exactly, retain stable and guard-changing
deterministic histories, check bounded linearizability, expose retry and
failure observations, and keep any one-step guarded primitive hypothetical.
No native CPU, coherence, circuit, device, energy, area, progress, multi-cell,
or ABA-prevention claim is admitted.

The completed
`context/waves/2026-08-13-compositional-language-encoding-reference/README.md`
retains the semantic language-encoding result. WP-SQ-074 implements the bounded
Rust lane in `src/compositional_language_encoding.rs` plus the report CLI
`src/bin/compositional_language_encoding_report.rs`: a 64-meaning
navigation corpus, a 128-meaning/two-template event corpus, semantic-first
IID/lexical/cross-feature/template splits, exact product-versus-packed alias
custody, factored/whole one-hot controls, deterministic factored/whole dense
controls, canonical text reports, and `--reproduce-against REPORT.txt`
second-process gates. The final accepted identity-matched pair classifies the
lane as semantic-only: factorization generalizes across both synthetic
corpora, while Squarebit ties ordinary packed features and strong factored
controls. The prior row/plane
runtime pair is retained as a measured null. The circuit-layer reference remains
`context/waves/2026-08-09-squarebit-native-operator-reference/README.md`,
while `context/waves/2026-08-09-squaresistor-compact-model-reference/README.md`
remains the delivered D0 dependency. WP-SQ-061 remains the active
terminal/device contract. WP-SQ-062 implements the deterministic Rust D0
compact model with typed SI-unit packets, one continuous alpha-power/
subthreshold owner transfer function per axis, explicit shared-source/body/
thermal/static-gate coupling, fail-closed nonconvergence, four DC states, all
12 directed transitions, matched controls, and a canonical synthetic text
report emitted by `src/bin/squaresistor_compact_report.rs`. WP-SQ-064 now
implements the bounded Rust D1 native-operator reference in
`src/squarebit_native_operators.rs`, consuming named WP-SQ-062 packets,
retaining exact typed operator semantics, typed circuit networks, matched
ordinary and vector controls, required negative controls, separate latency/
throughput reporting, deterministic Pareto and break-even sweeps, and a
canonical synthetic text report emitted by
`src/bin/squarebit_native_operators_report.rs`. Both layers remain simulated
and synthetic only; they are not SPICE, TCAD, layout signoff, or calibrated
silicon. WP-SQ-065/066 are the next trace-driven CPU-projection gates.
Process integration, analog sensing, and VLSI physical design remain named
review owners. TCAD, fabrication, retained memory, and measured CPU claims
remain later evidence. WP-SQ-060 now admits the exact unique-compressed
quadratic additive fitter after 6,144/6,144 frozen oracle agreement, a 46.1132x
single-thread speedup, and an 11.2690-minute projected K5 fit. The accepted K5
run scores 302,956 paired positions: all two-bit variants have severe absolute
quality loss, but additive remains nondominated at g32 and g64 and is eligible
for a separately specified K7 kernel bakeoff. WP-SQ-067 now freezes that first
x86-64 AVX2 lane with canonical digest-bearing payloads, matched conventional
bitplanes, explicit preparation/cache accounting, and reproducible noise
guards. WP-SQ-068 now implements the bounded Rust reference: canonical `SQK1`
artifact generation/validation, matched dense/lookup/additive/bitplane/
interaction kernels, and a report CLI with bounded `--quick` diagnostics plus
`--reproduce-against REPORT.txt` second-process admission checks. The final
identity-matched K7 pair is retained but held: eight of 96 additive
nondominance directions changed across processes. Eleven g64 warm-cache
`ADD-LUT` lanes were nondominated in both, while no packed-bitplane additive
lane survived both; this is conditional follow-up evidence rather than
admitted K7 evidence. WP-SQ-071 now freezes the first measured row/plane switching lane, and
WP-SQ-072 implements the bounded Rust reference in `src/row_plane_runtime.rs`
plus the report CLI `src/bin/row_plane_runtime_report.rs`. Exact packed
nibbles, fixed planes, eager dual coherence, deterministic sparse/medium/dense
fixtures, selector-visible phase counts, and second-process report binding are
implemented. The final identity-matched release pair is retained and
classifies adaptive switching as null: selected remains nondominated on both
owner fixtures at every density but has zero strict phase-shift wins across
lengths 16/64/256/1024.
Activation-aware fitting, optimized-kernel admission, sourced runtime
coefficients, physical devices, broader security, and novelty claims remain
held. Feature-policy migration and descriptor precision remain parallel tracks.
