# Algorithmic Research Roadmap

## Mission

Determine whether an exposed `B^2` cell creates measurable algorithmic or
architectural advantages over the strongest ordinary binary implementation of
the same information.

The current focus is multidimensional state across items. Numeric, complex,
field, spatial, and tagged interpretations remain co-equal research tracks.
The state-track question is whether row-coherent local transitions and
plane-wide population operations can coexist at a useful cost.

The default result is **no advantage**. A Squarebit result becomes interesting
only when it reduces at least one declared resource without hiding additional
work in packing, decoding, synchronization, routing, or peripherals.

## Claim ladder

Results advance one rung at a time:

1. **Encoding:** an idea is expressible with four states.
2. **Logical:** it uses fewer declared abstract operations or less depth.
3. **Architectural:** it reduces instructions, transfers, synchronization, or
   addressed storage under an explicit ideal machine.
4. **Simulated physical:** it wins under a published device-cost parameter
   range, including sensitivity analysis.
5. **Measured physical:** a characterized implementation beats matched
   controls with uncertainty reported.

No result inherits a higher rung automatically.

## Mandatory baselines

Every relevant experiment includes the strongest applicable controls:

- two separately addressed binary cells;
- packed binary fields in an ordinary word;
- conventional two-bit or radix-4 algorithms;
- bit-sliced or SIMD binary execution where applicable;
- ordinary word-wide atomic compare-and-swap for concurrency;
- scalar four-level storage when a physical storage claim is tested.

Comparing only against a one-bit-at-a-time implementation is insufficient.

## Cost accounting

The first experiments report a vector rather than one synthetic score:

- logical work and critical-path depth;
- comparisons, Boolean operations, and cross-axis operations;
- loads, stores, addressed cells, and logical bits transferred;
- full-cell and per-axis writes;
- branches, synchronization operations, retries, and contention;
- temporary storage and data movement;
- errors, correction overhead, and failed operations when modeled.

Weighted energy, area, or time scores are allowed only after their weights and
units are sourced or explicitly labeled as hypothetical.

## Research tracks

### S. Multidimensional state matrices

Model `S[item, dimension]` with local guarded transitions, explicit invalid
states, plane queries, item relations, and time-indexed snapshots. Compare
packed ordinary rows, bit-sliced/SIMD planes, scalar tables, sparse component
stores, and exposed Dimbit rows. Snapshot and in-place schedules are separate
experiments; row atomicity never implies multi-row atomicity. This is a
cross-cutting track for graph, control, reliability, topology, and tagged-state
workloads, not a replacement for numeric work or a claim of new matrix
mathematics.

The first admitted lowering bakeoff compares independent packed-row,
bit-plane, scalar-cell, and sparse-plane kernels. Two-item graph state is
exhaustive over every invariant-valid state and directed relation; two-item
workflow claim is exhaustive over every state and selection. The retained
fixtures show opposing access vectors, so no single layout winner is declared.

A follow-on dual-view trace compares one authoritative orientation with an
eagerly coherent row-plus-plane representation. It charges duplicated storage
and changed-counterpart writes while preserving direct mixed reads. This tests
whether orientation coexistence repays its maintenance cost; it does not imply
hardware atomicity or free access to both views.

The lazy-view control materializes individual secondary rows or planes on
demand, retains clean slices, invalidates only affected slices, and records
initial/peak/final representation bits. Its unbounded first cache may grow to
the eager-dual storage bound; bounded eviction and policy selection remain
separate future experiments.

The first finite-cache reference adds capacity zero through the full secondary
view and deterministic LRU replacement. Retained traces distinguish reuse from
thrashing and capacity eviction from semantic write invalidation. LRU remains
one conventional control; automatic orientation, capacity, and replacement
selection are still held.

The policy-control reference now adds FIFO and seven deterministic cold
workload families. It evaluates both orientations, both policies, and every
legal capacity while retaining the full event vector. A capacity-two
`A B A C A` fixture distinguishes LRU from FIFO, while capacity zero ties
exactly. No scalar winner is emitted; automatic selection remains held until
external trace custody, loss/weights, and train/test separation are frozen.

The first custody prerequisite is now implemented as a schema-v1 typed
in-memory corpus. Arbitrary programs replay across the full candidate matrix,
must match eager semantics, and aggregate only caller-declared metric/direction
pairs. Strict Pareto frontiers retain equal candidates and do not select a
winner. File ingestion, authenticity, representative traces, loss, and
train/test-separated prediction remain later gates.

The corpus now also has a canonical text-v1 interchange. Its dependency-free
parser requires caller-supplied limits for bytes, records, operations, and
metadata; validates exact const-generic shape and typed operations; and
normalizes admitted CRLF transport to canonical LF output. This is a bounded
in-memory ingestion boundary, not source authentication or file-system safety.

The first selection baseline now fits one fixed orientation/replacement/
capacity key on explicit weighted training-event loss and evaluates it
unchanged on a directly disjoint holdout corpus. Matched plane-scan controls
reach zero miss regret, but plane-to-row and row-to-plane shifts each incur
exact regret 9. The retained negative result establishes that a static layout
does not generalize across opposing access distributions.

A pre-outcome feature baseline now counts row- versus plane-oriented operations
and learns one policy for each observed dominant/balanced class. On mixed
training and a plane-heavy holdout, it reduces miss loss from the static
baseline's 6 to 0. With no plane-class training data it explicitly falls back
and retains regret 9. The contrast supports interpolation across observed
access modes, not extrapolation or a cost-free adaptive architecture.

Ordered deployment accounting now charges classification and separate
orientation, replacement, and capacity changes from the global static key. In
the mixed fixture, one orientation change has exact break-even cost 6; cost 5
wins by 1 and cost 7 loses by 1. Reordering the same logical decisions can
double orientation transitions and reverse the outcome. Any architecture claim
therefore needs sourced switching and migration coefficients.

### A. Atomic state transitions

Atomicity is a primary track. A Squarebit can expose an all-or-nothing
transition over `(x, y)` and may expose conditional per-axis transitions such
as controlled flip. Candidate workloads include queue-slot state, two-phase
protocol state, value/status pairs, occupancy/generation markers, and compact
finite-state machines.

The strongest control is ordinary word-wide CAS, not a pair of naive Boolean
writes. A logical CAS win is not expected merely because one cell has four
states. The research question is whether a physical two-axis cell can provide
the same or better linearizable transition with less area, traffic, energy, or
read-modify-write machinery.

WP-SQ-075 now freezes the guarded-flip follow-up. Unlike guarded exchange, the
desired target depends on the observed target state, so the packed owner is a
load plus mask/test/weak-CAS loop. The reference must retain exact wrapper
aliasing, stable and changing guards, bounded linearizability checks,
fetch-XOR only as a stable-guard control, and a symbolic one-step primitive
only as a hypothetical lower bound. WP-SQ-076 is reserved for implementation.

### B. Search

Test linear, binary, and hash-table search. Search order must be declared
because `B^2` has a natural partial order, while binary search requires an
imposed total order. Expected first result: probe complexity is unchanged;
only access, metadata, or atomic-update costs may differ.

### C. Sorting

Test comparison sort, sorting networks, counting sort over four states, and
least-significant-digit radix sort. Expected first result: two-bit digits halve
passes relative to radix-2 but tie conventional packed radix-4 at the logical
level. Any Squarebit advantage must survive that radix-4 control.

### D. Sets, predicates, and graph traversal

Test two co-resident predicate planes, bitmap intersections, frontier/visited
pairs, and atomic state marking. These workloads may exploit axis-parallel
Boolean operations or reduced metadata movement, but ordinary bit-slicing is a
mandatory baseline.

### E. State machines and control

Test four-state automata, branch-state encoding, tagged flags, and native
rotation or controlled-flip transitions. Count decoding and illegal-state
handling. Compare against two-bit lookup tables and ordinary atomic words.

### F. Reliability-aware algorithms

Inject per-axis, correlated, transition, and read-confusion faults. Determine
whether the product geometry helps detection or merely creates new coupled
failure modes.

### G. Squareword numeric kernels

Test two-lane integer pairs, complex fixed-point arithmetic, and explicit
base-4 scalars. These are separate typed interpretations of the same `B^16`
storage. Ordinary packed 16-bit arithmetic and SIMD complex kernels are
mandatory controls. Per-cell atomicity must not be promoted to word atomicity.
Test ripple and prefix carry implementations separately; operator notation
does not erase carry depth, routing, or atomic writeback cost.

The complex suite MUST compare direct four-multiply and Gauss three-multiply
lowerings for `CMUL`, plus fused `CMAC`, conjugate multiply, square, and norm.
Candidate hallmark workloads are FFT butterflies, complex dot products,
rotations, filters, and small matrix kernels. Ordinary scalar, packed, and SIMD
complex arithmetic remain mandatory controls.

### H. SquareGrid topology

Treat `SquareWord<N>` as only the linear specialization. Test 2D Boolean
planes, grid transpose/rotation, neighborhood reductions, image morphology,
bitboards, cellular automata, stencils, spatial prefix propagation, and
row/column/wavefront traversal. Search and sort remain useful linear controls
but cannot by themselves establish a topology advantage.

### I. GF(4) linear algebra

Interpret each Squarebit explicitly as `x + y*alpha` in the established field
`GF(4)`, then test matrix/vector products, matrix multiplication, elimination,
small coding matrices, and erasure or linear-network-coding fixtures. Compare
packed lookup, scalar polynomial-basis, bit-sliced Boolean-plane, and
table/SIMD implementations. Field mathematics and its coding applications are
prior art; the research question is whether exposed axes or grid topology
improve a declared architectural cost vector.

The first admitted symbolic trace finds no unconditional winner. Direct
coefficient multiplication uses four ANDs and three XORs; a factored form uses
three ANDs and four XORs at the same binary-gate depth. A packed 16-entry table
remains incomparable until its memory cost and latency are declared.

The next clarity experiment computes canonical RREF through typed field,
validated packed-LUT, and explicit X/Y backends. It tests invariants and
exhaustive agreement. Type-safety evidence is not treated as a measured human
defect-rate advantage, and an ordinary packed newtype remains a required
software-safety control.

The first end-to-end coding fixture maps two GF(4) message symbols to four code
symbols using a fixed rank-two generator. It must recover from every pair of
correct survivors through every elimination backend and reject insufficient or
inconsistent inputs before any reliability or performance promotion.

### J. Tagged quantities and provenance

Interpret a Squareword X lane as a signed numeric payload and its Y lane as a
versioned descriptor key. Test unit compatibility, lookup-selected exact
conversion, affine points versus intervals, source-policy merging, persistence,
and eventually dimension-changing multiply/divide. Compare against a packed
64-bit value/tag and conventional static units-of-measure types. Whole-word
atomicity and lookup cost remain separate architectural claims.

### K. LLM four-state quantization

Treat one Squarebit as a two-bit index into four reconstructed weight values,
never as a conventional 4-bit value. Compare unrestricted four-entry lookup,
axis-additive decode, axis-interaction decode, and packed uniform INT2 on exact
matrix-vector fixtures. The additive form is admitted only when the codebook
satisfies `c00 + c11 = c10 + c01`; otherwise lookup or the `x*y` interaction
must remain visible. Later real-model work must version tensors, group scales,
tokenizer, evaluation corpus, and perplexity procedure. Four-state storage and
unweighted operation counts alone cannot establish model quality or runtime.

The first trained-weight controls now show that global additive fitting reduces
but does not remove the reconstruction penalty. WP-SQ-057 freezes the next
whole-model test around the unchanged BF16 SmolLM2 owner, all 210 projection
matrices, immutable WikiText-2 positions, capacity-matched formats, and
quality-plus-metadata nondominance. Additive reconstruction advances to kernel
work only if it is not dominated at both group sizes. Activation-aware fitting
remains a later experiment with separate calibration custody.

The first K5 implementation exposed a scaling failure before inference:
applying the exact cubic K4 fitter to every group requires
101,183,385,600 weak-partition evaluations. WP-SQ-059 therefore inserts an
exact algorithmic gate. It separates cone faces, compresses repeated values,
enumerates only realizable symmetric-threshold cells, and retains the cubic
solver as oracle. K5 cannot resume on an approximate or merely parallelized
replacement.

WP-SQ-060 closed that blocker, and the accepted K5 run now covers 302,956
paired WikiText-2 positions. The scalar additive format is nondominated at
group sizes 32 and 64 because its reduced metadata creates a real
quality-storage tradeoff. Absolute two-bit quality is nevertheless poor:
additive perplexity reaches 10.81x and 15.47x the BF16 owner. K7 may therefore
test executable kernel costs, but it may not treat the K5 checkpoints as a
quality-preserving deployment result. WP-SQ-068 now implements the bounded
Rust AVX2 reference with canonical `SQK1` custody and held report generation;
measured admission still requires a release-mode second-process result.

## Execution phases

| Phase | Deliverable | Admission gate |
|---|---|---|
| 0 | Frozen cost, atomicity, and hallmark specifications | role fixed point; no code |
| 0S | Frozen multidimensional-state semantics | axes, constraints, schedules, atomicity, and controls separated; no code |
| 0T | Frozen SquareGrid topology and spatial suite | state/layout/algebra separation; no grid code |
| 0F | Frozen GF(4) scalar and matrix semantics | field/type/prior-art separation; no GF(4) code |
| 1 | Rust trace engine and primitive conformance tests | traces reproduce hand-worked cases |
| 2 | Atomic state-machine and contention bakeoff | linearizability checked; word CAS baseline present |
| 3 | Search and sort bakeoff | identical outputs; strongest baselines present |
| 4 | Squareword carry and complex-number bakeoff | ripple/prefix depth and packed/SIMD controls present |
| 5 | Bitmap, graph, and finite-state workloads | data movement and temporary storage counted |
| 5F | GF(4) matrix, elimination, and coding bakeoff | packed, bit-sliced, table/SIMD controls present |
| 5L | LLM four-entry codebook and matrix-vector bakeoff | exact decode equivalence; packed INT2 and LUT controls present |
| 6 | Fault injection and parameter sweeps | seeds, distributions, uncertainty, and nulls retained |
| 7 | Hardware-informed replay | weights tied to a declared device or circuit model |

## Promotion rule

A candidate advantage must be Pareto-improving in a named cost vector or
remain favorable across a declared range of weights. A win caused only by
omitting the strongest baseline is falsified. Null and negative results remain
first-class outputs.
