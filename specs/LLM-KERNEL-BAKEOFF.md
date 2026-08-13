# LLM Low-Bit Kernel Bakeoff Specification

Status: **specified** (`WP-SQ-067`)

## Purpose

Measure whether the K5-eligible additive four-level representation provides an
executable CPU advantage after admitting the strongest conventional packed
two-bit layouts and fused grouped-dot controls.

This is a target-specific kernel experiment. It does not improve model quality,
claim a new instruction set, or project a Squaresistor result.

## Falsifiable thesis

The working owner is the conventional packed low-bit CPU kernel: packed
indices, block metadata, fused decode, and vectorized accumulation.

The missing shared capability is a matched benchmark that gives the additive
format and ordinary packed bitplanes the same group factorization:

```text
base * sum(a)
  + dx * sum(a where x=1)
  + dy * sum(a where y=1)
```

The additive format advances only if one of its executable kernels is
nondominated in latency, throughput, bytes moved, and temporary storage against
all matched controls. If a conventional two-bit bitplane layout executes the
same identity at equal or lower cost, there is no Squarebit-specific CPU
kernel advantage.

## Target

V1 freezes:

- `x86_64-pc-windows-msvc`;
- one physical CPU host with runtime-verified AVX2 support;
- one pinned Rust stable toolchain and release profile;
- one benchmark thread pinned to one logical processor when the host permits;
- turbo/power policy, CPU identity, logical processor count, and available
  vector features recorded in the report;
- no GPU, accelerator, or cross-host aggregate claim.

Portable scalar code remains a correctness owner. The measured lane must use a
safe SIMD or established low-bit library seam; scalar bit-at-a-time code cannot
be the strongest performance baseline. Repository code remains `unsafe`-free.

## Frozen inputs

Use the pinned SmolLM2-135M artifact and K5 quantizers:

- model revision `93efa2f097d58c2a74874c7e644dbc9b0cee75a2`;
- safetensors SHA-256
  `80521b40281d6ce74e35c9282c22539e75aa0ac8578892b2a59955ef78d55da1`;
- group sizes 32 and 64;
- representative projection shapes:
  `576x576`, `1536x576`, and `576x1536`;
- actual frozen K5 indices and metadata for uniform INT2, unrestricted
  four-level, and optimal additive four-level;
- deterministic finite `f32` activation vectors generated before measurement.

The actual-index lane prevents synthetic ordinal balance from hiding decode or
cache behavior. A balanced synthetic lane remains a required control.

## Canonical benchmark artifacts

WP-SQ-068 must generate canonical ignored artifacts before any timed run:

```text
target/research/llm-kernel-bakeoff/
  actual-g32.sqk
  actual-g64.sqk
  balanced-g32.sqk
  balanced-g64.sqk
```

All integers are unsigned little-endian. There is no implicit alignment or
padding. Reserved bytes must be zero.

The fixed 100-byte file header is:

| Offset | Bytes | Field |
|---:|---:|---|
| 0 | 4 | ASCII magic `SQK1` |
| 4 | 2 | schema version `1` |
| 6 | 2 | header byte count `100` |
| 8 | 1 | lane tag: `1=actual`, `2=balanced` |
| 9 | 3 | reserved zero |
| 12 | 4 | group size: `32` or `64` |
| 16 | 4 | record count `9` |
| 20 | 40 | lowercase ASCII model revision, no terminator |
| 60 | 32 | raw model safetensors SHA-256 bytes |
| 92 | 8 | activation-generator seed |

The seeds are `1`, `2`, `3`, and `4` for actual-g32, actual-g64,
balanced-g32, and balanced-g64 respectively.

Exactly nine records follow, ordered first by tensor tag and then by
representation tag.

| Tensor tag | Frozen tensor | Rows | Columns |
|---:|---|---:|---:|
| 1 | `model.layers.0.self_attn.q_proj.weight` | 576 | 576 |
| 2 | `model.layers.0.mlp.gate_proj.weight` | 1,536 | 576 |
| 3 | `model.layers.0.mlp.down_proj.weight` | 576 | 1,536 |

| Representation tag | Representation | Metadata values per group |
|---:|---|---:|
| 1 | uniform INT2 `(minimum, scale)` | 2 |
| 2 | unrestricted `(level0, level1, level2, level3)` | 4 |
| 3 | additive `(midpoint, outer_offset, inner_offset)` | 3 |

Each record begins with this fixed 40-byte header:

| Offset | Bytes | Field |
|---:|---:|---|
| 0 | 1 | representation tag |
| 1 | 1 | tensor tag |
| 2 | 2 | reserved zero |
| 4 | 4 | rows |
| 8 | 4 | columns |
| 12 | 4 | groups per row: `columns / group_size` |
| 16 | 8 | ordinal payload byte count: `rows * columns / 4` |
| 24 | 8 | metadata `f32` value count |
| 32 | 8 | activation `f32` value count: `columns` |

The record payload immediately follows:

1. row-major ordinals packed four weights per byte, with the earliest ordinal
   in bits `1..0`, then `3..2`, `5..4`, and `7..6`;
2. metadata in row-major group order as exact IEEE-754 `f32` bit patterns in
   the representation-specific order above;
3. one activation vector as exact IEEE-754 `f32` bit patterns.

Actual-lane ordinals and metadata come from the frozen K5 quantizers.
Balanced-lane metadata is byte-identical to the corresponding actual record,
while ordinals repeat `0,1,2,3` in row-major order starting with zero in every
record.

Activation generation restarts from the file-header seed for every record.
For every activation, update a `u64` state:

```text
state ^= state >> 12
state ^= state << 25
state ^= state >> 27
bits = state * 2685821657736338717 mod 2^64
signed24 = i64(bits >> 40) - 2^23
activation = f32(signed24) / 2^23
```

The integer-to-`f32` conversion and power-of-two division are exact.

After the ninth record, append 32 raw SHA-256 bytes computed over every
preceding file byte, excluding the digest itself. The parser rejects trailing
bytes.

All header dimensions and payload counts are redundant validation fields and
must equal the frozen values. No implementation-private pretranspose, expanded
lookup table, alternate metadata order, string encoding, or extra record is
part of the canonical artifact.

Artifact generation includes K5 fitting, metadata rounding, ordinal packing,
and activation generation. Its wall time, peak temporary bytes, output bytes,
and SHA-256 are reported separately and excluded from steady-state kernel time.
Both measured processes must consume byte-identical artifacts and record the
same digest.

The one-shot kernel lane begins with the validated canonical artifact resident
in memory. It charges every runtime layout transform, bitplane transpose,
allocation, and materialization required by that kernel. File-system I/O and
K5 fitting are preparation results, not kernel latency. No lane may exempt a
conversion merely because its first implementation performed it before the
timer.

The cache-order sequence is exact. Warm one-shot runs timed preparation and
then timed execution with no synthetic thrash between them. Cold one-shot
thrashes immediately before the timed preparation so the canonical artifact is
cold for that transform, then runs execution without a second thrash that
would evict the newly prepared state. Warm steady-state prepares once outside
the timed lane and times execution only. Cold steady-state prepares once
outside the timed lane, then thrashes immediately before timed execution so
the prepared state remains logically resident but physically cold.

## Kernel set

| ID | Representation and work |
|---|---|
| `F32-OWNER` | Materialized `f32` weights and optimized dense dot/matvec owner. |
| `INT2-LUT` | Four packed ordinals per byte, per-group affine metadata, fused branchless decode and accumulation. |
| `U4-LUT` | Four packed ordinals per byte, four `f32` levels per group, fused lookup and accumulation. |
| `ADD-LUT` | Four packed ordinals per byte, three additive `f32` values per group, reconstruct selected level and accumulate. |
| `PACKED-BITPLANE-ADD` | Conventional two-bit indices lowered to two packed bitplanes and the exact three-sum additive identity. |
| `AXIS-ADD` | The same two bitplanes named as X/Y axes and the exact same three-sum identity. |
| `INTERACTION` | Two packed bitplanes plus an on-the-fly `x AND y` sum and four shared coefficient products. |
| `MATERIALIZE-THEN-F32` | Decode once into `f32`, then use the dense owner; reports conversion, temporary bytes, and reuse break-even separately. |

`PACKED-BITPLANE-ADD` and `AXIS-ADD` must have identical storage and
arithmetic. They are a mandatory semantic-alias control: naming two planes as
Squarebit axes cannot create a measured advantage. Because both labels dispatch
the same implementation, `PACKED-BITPLANE-ADD` is measured once and its
retained samples are reused for the `AXIS-ADD` report record. Independently
timing duplicate labels is prohibited: temporal noise cannot be interpreted as
an implementation difference.

The unrestricted and interaction lanes keep arbitrary four-entry codebooks
visible. The uniform lane remains the conventional capacity-matched control.

## Correctness

Before timing:

- every packed payload round-trips to the frozen ordinals and metadata;
- every kernel matches a direct `f32` decode-and-dot owner;
- identical kernels produce bitwise-identical output when operation order is
  frozen;
- otherwise use a predeclared absolute/relative tolerance derived from
  `f32::EPSILON`, dot length, and owner magnitude;
- NaN, infinity, invalid ordinals, malformed block lengths, unsupported SIMD,
  and accumulator overflow fail before measurement;
- warm-up output and every retained sample digest are checked.

No timed sample may skip correctness because an earlier fixture passed.

## Measurement protocol

For every kernel, shape, group size, and input lane:

1. warm instruction and data paths with a fixed untimed pass;
2. for warm-cache lanes, calibrate an iteration count that produces at least
   125 ms in the calibration probe, then require at least 100 ms median retained
   time per sample;
3. for cache-thrash lanes, retain exactly one cold execution per independent
   sample; do not batch cold executions behind a warm-lane calibration target;
4. retain at least 30 independent samples;
5. report median, p5, p95, minimum, and median absolute deviation;
6. randomize kernel order with a recorded deterministic seed;
7. run one warm-cache and one cache-thrash lane;
8. prevent dead-code elimination with an output digest;
9. record preparation time separately from steady-state execution.

Each cold sample performs the declared cache-thrash conditioning once and then
one measured execution. Calibrating cold lanes by measured kernel time is
prohibited because it multiplies untimed conditioning work and makes one
retained sample a batch of separately conditioned calls rather than one
independent cold observation.

Warm-lane calibration is validated against the retained median, not the
minimum. The minimum remains reported as variance evidence but cannot invalidate
an otherwise adequate calibrated batch because one faster observation fell
slightly below the target. The 25% calibration headroom prevents ordinary
probe-to-retained variation from repeatedly placing the retained median just
below 100 ms.

Report:

- one-shot latency per output vector;
- reciprocal throughput in output vectors/s and source weights/s;
- exact payload, metadata, activation, output, and temporary bytes;
- effective bytes/s without claiming hardware-counter accuracy;
- preparation/packing time;
- materialization reuse break-even;
- speedup ratios against `INT2-LUT`, `U4-LUT`,
  `PACKED-BITPLANE-ADD`, and `F32-OWNER`;
- code size or dependency surface when a specialized backend is added.

Wall time is the V1 measured quantity. Cycle, cache-miss, energy, or instruction
claims require a separately verified counter lane and may not be inferred from
wall time.

## Packing and ownership

Offline model fitting and canonical-artifact generation are excluded from
steady-state kernel time but remain reported. Runtime packing, layout
transposition, activation conversion, output conversion, and temporary
allocation are charged to the lane that requires them.

Prepacked weights may be amortized only in a separate repeated-use result. The
one-shot lane includes every conversion not already present in the frozen
serialized representation.

## Decision rule

Compare kernels separately by shape, group size, cache lane, and one-shot versus
steady-state mode. Kernel A strictly dominates B when A has:

- no greater median latency;
- no lower median throughput;
- no greater resident input bytes;
- no greater peak temporary bytes;
- no greater preparation cost in one-shot mode; and
- at least one strict improvement beyond the measured noise guard.

For a positive measured metric `m`, define:

```text
mad_fraction(m) = MAD(m) / median(m)
noise(A,B) = max(0.01, mad_fraction(A) + mad_fraction(B))
```

Zero or nonfinite medians reject the report. For latency or preparation cost,
A is no worse than B when:

```text
median_A <= median_B * (1 + noise(A,B))
```

and is strictly better when:

```text
median_A < median_B * (1 - noise(A,B))
```

For throughput, reverse the inequalities. `resident_input_bytes` is the exact
packed ordinals, representation metadata, and activation bytes required when
the timed call begins. `peak_temporary_bytes` is the maximum additional live
allocation or transformed payload required by the kernel, excluding its output
vector because output shape is identical. These are separate objectives and
are never summed. Exact byte counts have no statistical guard: lower is better
and equality is a tie. A dominance result requires all no-worse conditions and
at least one strict timing or exact-byte improvement.

The second process recomputes its own medians, MADs, guards, and dominance
classification. A win is reproducible only when both processes report the same
direction. A disagreement is retained as inconclusive, not averaged into a
win.

Additive earns a conventional CPU kernel result only if `ADD-LUT` or the
three-sum additive kernel is nondominated against every matched conventional
control plus the matched same-case `INTERACTION` control where that lane is
defined, in at least one frozen lane, and the win reproduces in a second
process.

A difference between `AXIS-ADD` and `PACKED-BITPLANE-ADD` is a benchmark defect
unless traced to a declared layout or implementation difference. It is never
Squarebit evidence.

## Required negative controls

- scalar bit-at-a-time implementations lose to the optimized packed owner;
- axis and conventional bitplane aliases tie;
- interaction work is no faster merely because it shares the axis API;
- cold-cache performance can erase a warm-cache decode win;
- materialization can win only after its measured reuse break-even;
- metadata reduction can reduce bytes without reducing latency;
- group-size 64 can reduce metadata while worsening tail latency;
- a faster microkernel can remain irrelevant to end-to-end inference;
- severe K5 two-bit quality loss remains visible beside every runtime result.

## Prior art and comparison boundary

- [llama.cpp](https://github.com/ggml-org/llama.cpp) is the conventional owner
  precedent for block-quantized formats, prepacked metadata, fused low-bit
  decode, architecture-specific SIMD backends, and dedicated benchmarking.
- [bitnet.cpp](https://github.com/microsoft/BitNet) is the adjacent precedent
  for treating low-bit layout and CPU kernels as co-designed infrastructure
  and for reporting target-specific speed rather than operation counts alone.
- [oneDNN](https://github.com/oneapi-src/oneDNN) remains an optimized dense
  matmul owner where its supported data types apply; unsupported two-bit
  behavior must not be invented.

These systems are controls and design precedents, not evidence that Squarebit
is novel or faster.

## Boundaries

This wave does not claim:

- acceptable two-bit model quality;
- task or generation quality;
- GPU, ARM, AVX-512, AMX, or multi-core performance;
- end-to-end token-generation speed;
- ISA support for dimensional bits;
- CPU evidence for a Squaresistor or native two-axis memory cell.

## Exit gate for WP-SQ-068

- all kernels produce matched outputs before timing;
- the strongest packed-bitplane control receives identical factoring;
- preparation, payload, metadata, temporary storage, and cache state are
  charged explicitly;
- results reproduce in a second process;
- null and loss regions remain in the report;
- no unresolved critical or major role finding;
- all repository validation gates pass.
