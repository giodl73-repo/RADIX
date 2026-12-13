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

The current investigation focuses on state across items:
`S[item, dimension]`. A row is one item's multidimensional state; a column is
one state plane across a population. Numeric lanes, complex values, `GF(4)`,
tagged quantities, and spatial models remain parallel research tracks.

## Reproduce the row and plane comparison

From this directory, run:

    cargo test --locked --test state_bakeoff retained_fixtures_show_row_and_plane_access_tradeoff

Fresh-checkout status: Cargo cannot resolve the yanked Serde 1.0.229 pin
without a retained compatible lockfile. See the [acceptance record](ACCEPTANCE.md)
for the run conditions and remaining reproducibility work.

The [fixture](tests/state_bakeoff.rs) fixes two inputs: an eight-item workflow
with four state dimensions and one selected item, and an eight-item path graph
with three state dimensions. Both layouts must produce the same output state
for each input.

| Operation | Packed rows | Bit planes |
| --- | --- | --- |
| Update the selected workflow item | 1 row read | 4 plane-word reads |
| Run one graph state round | 16 row reads, 8 row writes | 3 plane-word reads, 2 plane-word writes |

The counters describe logical accesses in this implementation. They establish
an access-pattern tradeoff on the retained inputs. Wall-clock performance and
physical storage costs require separate measurements.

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

The first physical-device contract is the hypothesized **Squaresistor**: a
volatile vector-output device mapping two gate controls to two separately
sensed channel currents while sharing declared physical infrastructure. It is
not assumed to exist or outperform two transistors; the specification is
designed to make that proposition falsifiable.

## Initial model

The Rust reference implementation provides:

- const-generic `DimBit` values from `B^1` through `B^128`;
- componentwise `AND`, `OR`, and `XOR`;
- full and per-axis complement;
- axis permutation and controlled flip;
- Squarebit quarter-turn rotation;
- Hamming distance and Gray traversal.
- `SquareWord<N>` with independent lane carry and wrapping complex arithmetic;
- direct and Gauss `CMUL`, `CMAC`, square, norm, conjugate, and multiply-by-i.
- packed `AtomicSquarebit` with full CAS, guarded axis exchange/flip, validated
  memory ordering, and retry accounting.
- a four-state single-slot queue bakeoff comparing guarded-axis transitions
  with exact packed-word CAS.
- `SquareGrid<W,H>` and the eight-bit-capacity `SquareByte = SquareGrid<2,2>`,
  with Boolean planes and explicit spatial geometry.
- typed `Gf4` field symbols and `Gf4Matrix<C,R>` linear algebra with exact
  cell-for-cell `SquareGrid` conversion.
- exact direct, three-product, and packed-LUT GF(4) multiplication traces,
  including exhaustive 2-by-2 matrix equivalence and unweighted costs.
- canonical GF(4) reduced-row-echelon form across typed, packed-LUT, and X/Y
  backends, exhaustively checked for all 4,096 two-by-three matrices.
- a four-of-two GF(4) erasure code that reconstructs every message from any two
  correct survivors across all three elimination backends.
- `TaggedQuantity32`, using X for a signed value and Y for a versioned unit,
  quantity-kind, and source descriptor with exact checked conversions.
- `StateMatrix<I,D>` with deterministic constraints, guarded row transitions,
  scalar and dimension-plane views, snapshot rounds, directed relations,
  explicit in-place schedules, and unweighted operation traces.
- independent packed-row, bit-plane, scalar-cell, and sparse-plane state
  kernels for graph propagation and guarded workflow claims, with exhaustive
  bounded equivalence and unweighted layout-specific costs.
- row-only, plane-only, and eagerly coherent dual-view state traces that expose
  reconstruction, redundant storage, and changed-counterpart write costs.
- row-primary and plane-primary lazy-view traces with granular cache fills,
  hits, invalidations, write allocation, and initial/peak/final storage.
- capacity-bounded LRU secondary views with zero-capacity bypass, deterministic
  eviction, occupancy limits, and locality-versus-thrashing traces.
- deterministic LRU/FIFO policy controls and seven cold state-view workload
  families spanning scans, hot sets, mixed access, invalidation, and phases,
  evaluated over both orientations and every legal capacity without a weighted
  winner.
- schema-v1 provenance-bearing in-memory trace corpora with arbitrary-program
  replay, checked objective aggregation, and conditional Pareto frontiers that
  retain ties and emit no automatic recommendation.
- canonical dependency-free corpus text interchange with strict grammar,
  const-shape reconstruction, and caller-declared byte, record, operation, and
  metadata limits.
- an explicit-loss static policy holdout baseline that rejects direct split
  leakage, retains all ties, and reports best-fixed-policy test regret,
  including a required row/plane distribution-shift failure.
- a pre-outcome row/balanced/plane operation-mix selector that learns one key
  per observed class, falls back explicitly for unseen classes, and reports
  static, class-oracle, and per-trace-oracle holdout losses.
- ordered feature-deployment accounting with separate classification,
  orientation, replacement, and capacity charges plus exact static break-even
  comparisons.
- a bounded row/plane runtime bakeoff over exact 128-item packed-nibble rows,
  four `u128` planes, and an eager coherent dual, with deterministic
  sparse/medium/dense fixtures, frozen selector-visible phase counts,
  conversion-aware policy measurement, a held quick-report CLI, and
  second-process accepted-report admission checks.
- a bounded compositional-language encoding bakeoff over a 64-meaning
  navigation corpus and a 128-meaning/two-template event corpus, with
  semantic-first IID/lexical/cross-feature/template splits, exact
  product-versus-packed alias custody, factored and whole one-hot controls,
  deterministic factored and whole dense learned controls, and a held report
  CLI that currently classifies the lane as semantic-only pending a second
  independent accepted run.
- four-state LLM weight codebooks with exact additive-separability and
  interaction decompositions, plus equivalent lookup, axis, and packed-INT2
  matrix-vector traces.
- groupwise low-bit dot products that reduce per-weight multiplication to
  shared coefficient products, with an equal-strength packed-bitplane control
  demonstrating no Squarebit-specific algorithmic advantage.
- digest-verified trained SmolLM2 weight analysis across 6,144 groups, finding
  rare exact separability and a 0.8866 percentage-point energy-normalized
  reconstruction penalty for projected-and-reassigned additive codebooks.
- an exact unique-compressed additive fitter that enumerates the symmetric
  threshold arrangement by cone face in quadratic unique-value time, retains
  the cubic weak-boundary owner as an explicit diagnostic oracle, and passes
  6,144/6,144 frozen K4 comparisons with a 46.1132x single-thread speedup and
  an 11.2690-minute projected K5 fit.
- an offline whole-model SmolLM2 quality evaluator that verifies frozen
  artifacts, quantizes all 210 projection matrices, reuses one Candle owner
  path, and streams 302,956 paired WikiText-2 positions. The accepted result
  finds severe absolute two-bit quality loss. Additive remains nondominated at
  group sizes 32 and 64 inside the frozen capacity-matched two-bit set, while
  uniform INT4 g64 dominates additive g32 at equal total storage. The remaining
  g64 tradeoff advances to a separately specified kernel bakeoff.
- a bounded LLM kernel-bakeoff reference that generates canonical digest-bearing
  `SQK1` artifacts for the four frozen actual/balanced `g32`/`g64` lanes,
  validates provenance and framing exactly, benchmarks matched dense/lookup/
  additive/bitplane/interactions kernels through a safe runtime-dispatched SIMD
  seam, and emits held reports until a release-mode second process reproduces
  the same direction.
- a synthetic Squaresistor compact coupled-device reference with typed SI-unit
  packets, continuous alpha-power/subthreshold owner channels, explicit shared
  source/body/gate/thermal coupling, deterministic operating-point solves,
  four DC states, all 12 directed transitions, matched controls, and a
  canonical provenance-bearing text report CLI.
- a synthetic native-operator circuit reference consuming named WP-SQ-062
  packets, exact `BUF.XY`/`NOT.XY`/`AND.XY`/`OR.XY`/`XOR.XY`/`FLIP`/`SWAP`/
  `ROT`/`CFLIP`/`MUX`/`CMP` semantics, typed circuit networks, matched owner
  baselines and negative controls, separate latency-versus-throughput
  characterization, deterministic Pareto and break-even sweeps, and a
  canonical provenance-bearing text report CLI.

The first queue-slot result is deliberately negative at the logical-operation
level: optimized guarded exchange and exact packed CAS tie for this lifecycle.
The result narrows any remaining advantage to physical implementation cost or
a workload whose output depends on the observed target, such as guarded flip.

The hallmark trace suite also compares linear/binary search, stable comparison
sort, and radix-2/4/16 sorting without assigning unsourced physical weights to
binary or Squarebit cells.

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
- [Squaresistor vector-device concept](docs/SQUARESISTOR.md)
- [Squaresistor and native-CPU simulation roadmap](docs/HARDWARE-SIMULATION-ROADMAP.md)
- [Algorithmic research roadmap](docs/ALGORITHM-ROADMAP.md)
- [Multidimensional state](docs/MULTIDIMENSIONAL-STATE.md)
- [State matrix specification](specs/STATE-MATRICES.md)
- [Dual-view state coherence specification](specs/DUAL-VIEW-STATE.md)
- [Lazy state view specification](specs/LAZY-VIEW-STATE.md)
- [Bounded lazy view specification](specs/BOUNDED-LAZY-VIEW.md)
- [View workload and replacement-policy specification](specs/VIEW-WORKLOAD-POLICIES.md)
- [View trace corpus and Pareto specification](specs/VIEW-TRACE-CORPUS.md)
- [View trace text format v1](specs/VIEW-TRACE-TEXT-V1.md)
- [Static view-policy holdout specification](specs/STATIC-VIEW-POLICY-HOLDOUT.md)
- [Feature-conditioned view-policy holdout specification](specs/FEATURE-VIEW-POLICY-HOLDOUT.md)
- [Feature-policy switching overhead specification](specs/FEATURE-POLICY-SWITCHING.md)
- [Squarebit and large language models](docs/LLM-APPLICATIONS.md)
- [LLM four-state quantization specification](specs/LLM-QUANTIZATION.md)
- [LLM grouped low-bit dot-product specification](specs/LLM-GROUPED-DOT.md)
- [LLM real-tensor codebook-fitness specification](specs/LLM-TENSOR-FIT.md)
- [LLM globally optimal additive-codebook specification](specs/LLM-ADDITIVE-OPTIMUM.md)
- [LLM exact additive-fit scaling specification](specs/LLM-ADDITIVE-SCALING.md)
- [LLM whole-model quality specification](specs/LLM-WHOLE-MODEL-QUALITY.md)
- [LLM low-bit kernel bakeoff specification](specs/LLM-KERNEL-BAKEOFF.md)
- [LLM low-bit kernel bakeoff result](docs/LLM-KERNEL-BAKEOFF-RESULT.md)
- [Squarebit bright-spot sweep](docs/SQUAREBIT-BRIGHT-SPOT-RESULT.md)
- [Row/plane runtime bakeoff specification](specs/ROW-PLANE-RUNTIME-BAKEOFF.md)
- [Row/plane runtime bakeoff result](docs/ROW-PLANE-RUNTIME-RESULT.md)
- [Compositional language encoding specification](specs/COMPOSITIONAL-LANGUAGE-ENCODING.md)
- [Compositional language encoding result](docs/COMPOSITIONAL-LANGUAGE-ENCODING-RESULT.md)
- [SmolLM2 tensor source record](docs/LLM-TENSOR-SOURCE.md)
- [SmolLM2 whole-model quality source record](docs/LLM-QUALITY-SOURCE.md)
- [SmolLM2 whole-model quality result](docs/LLM-WHOLE-MODEL-QUALITY-RESULT.md)
- [SmolLM2 codebook-fitness result](docs/LLM-TENSOR-FIT-RESULT.md)
- [SmolLM2 globally optimal additive-codebook result](docs/LLM-ADDITIVE-OPTIMUM-RESULT.md)
- [Exact additive-fit scaling design note](docs/LLM-ADDITIVE-SCALING.md)
- [Cost-model specification](specs/COST-MODEL.md)
- [Squaresistor vector-output device specification](specs/SQUARESISTOR-DEVICE.md)
- [Squaresistor compact coupled-model specification](specs/SQUARESISTOR-COMPACT-MODEL.md)
- [Squarebit native-operator circuit specification](specs/SQUAREBIT-NATIVE-OPERATOR-CIRCUITS.md)
- [Squarebit cross-layer performance specification](specs/SQUAREBIT-CROSS-LAYER-PERFORMANCE.md)
- [Hallmark algorithm specification](specs/HALLMARK-ALGORITHMS.md)
- [Atomicity specification](specs/ATOMICITY.md)
- [Guarded-flip atomicity bakeoff specification](specs/GUARDED-FLIP-ATOMICITY.md)
- [Semi-atomic operation catalog](docs/SEMI-ATOMIC-OPERATIONS.md)
- [Squarewords and number interpretations](docs/SQUAREWORDS.md)
- [Squareword operator specification](specs/SQUAREWORD-OPERATORS.md)
- [State, layout, and algebraic topology](docs/TOPOLOGY.md)
- [SquareGrid topology specification](specs/SQUAREGRID.md)
- [GF(4) Squarebit algebra specification](specs/GF4.md)
- [Squarebits as GF(4) matrices](docs/GF4-MATRICES.md)
- [GF(4) lowering bakeoff specification](specs/GF4-LOWERING.md)
- [GF(4) elimination and verification specification](specs/GF4-ELIMINATION.md)
- [GF(4) four-of-two erasure specification](specs/GF4-ERASURE-42.md)
- [Tagged quantity and provenance specification](specs/TAGGED-QUANTITIES.md)
- [Value, type, unit, and source](docs/TAGGED-QUANTITIES.md)
- [Descriptor algebra and precision specification](specs/DESCRIPTOR-ALGEBRA.md)
- [Tagged-computing prior art](docs/TAGGED-PRIOR-ART.md)
- [Formation and historical leads](docs/RESEARCH-LEADS.md)

## Run the tests

```powershell
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
```

## Generate the compositional-language encoding report

```powershell
cargo run --release --bin compositional_language_encoding_report -- target/research/compositional-language-encoding/compositional_language_encoding_accepted_pass_1.txt
cargo run --release --bin compositional_language_encoding_report -- target/research/compositional-language-encoding/compositional_language_encoding_quick.txt --quick
```

The lane is a synthetic semantic-encoding benchmark only. Product-versus-packed
alias custody is exact, and admission still requires a second accepted process
run with `--reproduce-against REPORT.txt`.

## Generate the synthetic Squaresistor compact report

```powershell
cargo run --bin squaresistor_compact_report -- target/research/squaresistor-compact/synthetic-sweep-report.txt
```

The report is synthetic and simulated only. It is not SPICE, TCAD, or a
calibrated silicon claim.

## Generate the synthetic native-operator report

```powershell
cargo run --bin squarebit_native_operators_report -- target/research/squarebit-native-operators/synthetic-operator-report.txt
```

The report is synthetic effective-arc circuit evidence only. It is not layout
signoff, Liberty timing, SPICE, TCAD, or a CPU performance claim.

## Benchmark exact additive-fit scaling

```powershell
cargo run --release --bin llm_additive_scaling_report -- `
  target/research/smollm2-135m/model.safetensors `
  target/research/llm-additive-scaling/frozen-k4-report.txt
```

The CLI verifies frozen custody and never substitutes synthetic groups.
`--synthetic OUTPUT.txt` is a separate diagnostic mode whose admission remains
held.

## Run the held LLM kernel bakeoff report

```powershell
cargo run --release --bin llm_kernel_bakeoff_report -- `
  target/research/llm-kernel-bakeoff/held-report.txt --quick
```

The CLI always regenerates and validates the canonical `SQK1` artifacts before
timing. `--quick` is a bounded diagnostic mode over the smallest actual-lane
warm-cache steady-state slice and cannot admit a result. Default mode runs the
full accepted matrix but still remains held until a second process reproduces
the same additive-control direction.

To retain the second process as the admitted copy, run the accepted matrix
twice and point the second pass at the first report:

```powershell
cargo run --release --bin llm_kernel_bakeoff_report -- `
  target/research/llm-kernel-bakeoff/full-pass-1.txt

cargo run --release --bin llm_kernel_bakeoff_report -- `
  target/research/llm-kernel-bakeoff/full-pass-2.txt `
  --reproduce-against `
  target/research/llm-kernel-bakeoff/full-pass-1.txt
```

## Naming

- **Squarebit** is the repository and the two-dimensional cell.
- **Dimensional Bit Computing** is the general theory.
- **Dimbit** is acceptable shorthand for an arbitrary-dimensional value.
- **Quadrant Computing** is the proposed Squarebit architecture.

`Shapebit` is broader but hides the independent-axis requirement. `Spacebit`
suggests physical space or aerospace. Squarebit plus Dimensional Bit Computing
keeps both the memorable object and the extensible theory.

## License

SQUAREBIT-owned software and ordinary technical documentation use MIT.
Datasets, model checkpoints, and third-party material retain their own terms.
See [LICENSE](LICENSE).
