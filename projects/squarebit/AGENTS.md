# Squarebit Agent Instructions

Read `CONTEXT.md`, `README.md`, and `.roles/ROLE.md` before changing the
project. Squarebit is a research-and-reference implementation governed by
recorded role review.

Use `docs/ALGORITHM-ROADMAP.md` for the cross-project research program. Use
this file for execution order and admission gates. The active wave named in
`CONTEXT.md` is authoritative when it is narrower than the general roadmap.

Keep mathematical equivalence, architectural hypothesis, simulated result,
and physical-device claim separate. Advance claims only through a wave record
with no unresolved critical or major findings. Preserve negative results and
prior art. Run the documented tests before declaring implementation work
complete.

The active physical-device contract is
`specs/SQUARESISTOR-DEVICE.md`. Do not treat a dual-gate scalar-output
transistor, two colocated conventional transistors, or a four-level conductance
cell as a conforming Squaresistor without the specified separate outputs,
coupling characterization, and matched cost accounting.

Hardware simulation advances only through:

1. `specs/SQUARESISTOR-COMPACT-MODEL.md`;
2. `specs/SQUAREBIT-NATIVE-OPERATOR-CIRCUITS.md`;
3. `specs/SQUAREBIT-CROSS-LAYER-PERFORMANCE.md`.

WP-SQ-062 is now implemented as the bounded synthetic Rust reference in
`src/squaresistor_compact.rs` plus the report CLI
`src/bin/squaresistor_compact_report.rs`. Treat its packets and outputs as
synthetic simulated fixtures only, not as SPICE decks, TCAD, or silicon data.

WP-SQ-064 is now implemented as the bounded synthetic Rust D1 reference in
`src/squarebit_native_operators.rs` plus the report CLI
`src/bin/squarebit_native_operators_report.rs`. Treat its effective timing
arcs, route/load estimates, Pareto sweeps, and operator admissions as
synthetic simulated circuit evidence only, not as layout signoff, foundry
characterization, or CPU performance proof.

Do not assign an automatic 2x speedup, preserve the baseline clock after slower
timing, or call an ISA-named binary emulation native.

All executable models, emulators, simulators, benchmarks, and production tools
must be written in Rust unless the user explicitly changes this rule. Small
shell commands may orchestrate validation, but must not become a second model
implementation.

## Wave protocol

Research proceeds in reviewed pairs unless the work is documentation-only:

1. create a specification work package and pre-implementation role review;
2. close every critical and major finding before code;
3. implement the smallest experiment that satisfies the frozen specification;
4. preserve failed controls, null results, and proof corrections;
5. create a reference/result work package and post-implementation role review;
6. update `CONTEXT.md`, `README.md`, and the relevant roadmap or result page;
7. run every repository validation gate.

A roadmap sentence, held requirement, or proposed work-package number is not a
specification. Do not implement a new empirical wave until its source custody,
selection rules, metrics, baselines, failure behavior, and claim boundary are
frozen in `specs/` and admitted by the roles.

## LLM evidence roadmap

The LLM track advances in this order. A later stage cannot be used to promote
an earlier claim.

| Stage | Question | Status and governing artifact |
|---|---|---|
| K1: codebook semantics | What does one four-state/two-bit index mean? | implemented: `specs/LLM-QUANTIZATION.md` |
| K2: grouped arithmetic | Does additive decode reduce exact abstract dot-product work? | implemented: `specs/LLM-GROUPED-DOT.md` |
| K3: trained-weight projection | How close are unrestricted learned levels to the additive identity? | implemented: `specs/LLM-TENSOR-FIT.md` |
| K4: global additive fit | What is the best possible additive scalar codebook on the frozen groups? | implemented: `specs/LLM-ADDITIVE-OPTIMUM.md` |
| K4S: exact fit scaling | Can the same global additive optimum be found without cubic weak-triple enumeration? | implemented and admitted: `context/waves/2026-08-10-llm-additive-scaling-reference/`; 6,144/6,144 exact frozen agreement, 46.1132x speedup, 11.2690-minute projected K5 fit |
| K5: whole-model quality | Does the additive format preserve perplexity, logits, and token decisions against capacity-matched controls? | implemented and admitted: 302,956 paired positions; additive remains nondominated inside the frozen two-bit set, but quality loss is severe and g32 is dominated by uniform INT4 g64 at equal total storage |
| K6: activation-aware fitting | Can frozen calibration activations reduce quality loss without test leakage? | **unspecified; separate specification required after K5 baseline** |
| K7: executable kernels | What are measured CPU/GPU decode, dot-product, memory, and metadata costs? | x86-64 AVX2 specification admitted as WP-SQ-067; bounded WP-SQ-068 reference implemented with held report/benchmark custody pending a release-mode two-process result |
| K8: architecture/device projection | Do exposed axes win after sensing, writes, peripherals, faults, area, and energy? | **held until sourced coefficients or characterized hardware exist** |

The WP-SQ-069/070 bright-spot sweep limits new work to guarded flip, sparse
graph density, and measured row/plane switching. Existing semantic tracks do
not automatically receive a benchmark; known nulls remain mandatory controls.

WP-SQ-071 freezes that first mixed-orientation runtime lane. WP-SQ-072 now
implements the bounded Rust reference in `src/row_plane_runtime.rs` plus the
report CLI `src/bin/row_plane_runtime_report.rs`. Exact 128-item packed
nibbles, four `u128` planes, eager dual coherence, deterministic workloads,
conversion-aware timing, and `--reproduce-against REPORT.txt` admission checks
are implemented. `--quick` remains a held diagnostic; an accepted release-mode
two-process report is still required before any runtime bright-spot claim.

WP-SQ-073 freezes the synthetic compositional-language encoding lane.
WP-SQ-074 now implements the bounded Rust reference in
`src/compositional_language_encoding.rs` plus the report CLI
`src/bin/compositional_language_encoding_report.rs`. The lane retains the
64-meaning navigation corpus, the 128-meaning/two-template event corpus,
semantic-first IID/lexical/cross-feature/template splits, exact product versus
packed alias custody, strong factored and whole controls, deterministic
factored/whole dense learned controls, and canonical reports with
`--reproduce-against REPORT.txt` second-process gates. The final accepted
identity-matched pair classifies the lane as semantic-only: factorization is
useful, but product state ties ordinary packed features.

### K5 required specification

Before whole-model code, freeze at minimum:

- immutable model weights, tokenizer, model configuration, and licenses;
- exact corpus revision, split, byte/token custody, context length, stride,
  truncation, and sample count;
- BF16 baseline reproduction tolerance;
- conventional uniform INT2, unrestricted four-level, globally optimal
  additive, and any higher-bit sanity control;
- which tensors are quantized or retained at higher precision;
- group orientation, group sizes, scale/zero-point/metadata representation,
  rounding, tie rules, and serialization;
- perplexity definition and denominator, cross-entropy accumulation precision,
  logit divergence, top-token agreement, and failure thresholds;
- paired evaluation on identical token positions with no outcome-dependent
  exclusions;
- memory accounting including codebooks, scales, exceptions, alignment, and
  retained BF16 tensors.

WP-SQ-057 is the admitted specification. WP-SQ-058 is reserved for the Rust
reference and result.

### K6 activation-aware gate

Activation-aware work is not part of the first whole-model baseline. Its own
specification must separate calibration from evaluation data, freeze activation
collection points and importance equations, include an unweighted control, and
charge calibration data, time, and metadata. It must report whether gains come
from the additive constraint, ordinary importance weighting, or both.

### K7 kernel gate

Quality survival does not imply runtime advantage. Kernel work must name a
target ISA/device and compare ordinary packed INT2, unrestricted lookup,
axis-additive decode, and interaction decode at equal outputs. Measure packing,
extraction, metadata loads, coefficient work, accumulation, memory traffic,
latency, throughput, and temporary storage. Report conventional optimized
libraries where applicable; do not compare only with scalar bit-at-a-time code.

WP-SQ-067 freezes the first lane on x86-64 AVX2. It requires actual K5 indices,
warm/cold cache measurements, one-shot and steady-state accounting, a
materialization break-even control, and a semantic-alias tie between ordinary
packed bitplanes and named X/Y axes.

WP-SQ-068 now implements the bounded Rust reference in
`src/llm_kernel_bakeoff.rs` plus the report CLI
`src/bin/llm_kernel_bakeoff_report.rs`. Canonical `SQK1` artifacts are written
under ignored `target/research/llm-kernel-bakeoff/`. `--quick` remains a held
diagnostic; `--reproduce-against REPORT.txt` admits only the second
release-mode full-matrix report when benchmark identity and additive-control
directions reproduce. The wave remains held until that evidence exists.

## LLM promotion rules

- Weight SSE is not model quality.
- Perplexity is not task quality or generation quality.
- Model quality is not kernel performance.
- Kernel performance on conventional hardware is not evidence for a physical
  two-axis cell.
- Four states carry two bits; never describe one Squarebit as a conventional
  four-bit/16-state value.
- Additive structure is useful only when its constraint and any exceptions or
  interaction terms remain visible in storage and cost accounting.

## Data and generated artifacts

Raw models, corpora, tokenizer files, calibration captures, generated
checkpoints, and raw benchmark reports belong under ignored `target/research/`
unless a specification explicitly establishes a different custody location.
Version source identities, immutable revisions, digests, selection manifests,
and summarized results in tracked documents. Never commit third-party model or
corpus payloads merely because they are small enough.

## Validation

Before declaring a wave complete, run:

```powershell
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-targets
python C:\src\tracker\repos\standards-protocols\roles\tools\check_roles.py .
git diff --check
```
