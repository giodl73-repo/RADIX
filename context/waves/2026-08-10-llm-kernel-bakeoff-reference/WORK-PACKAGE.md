# WP-SQ-068: LLM low-bit kernel bakeoff reference

## Objective

Implement the smallest complete Rust reference that satisfies WP-SQ-067:
canonical `SQK1` custody, exact artifact validation, matched low-bit kernels,
deterministic warm/cold and one-shot/steady-state benchmarking, and held
reporting until a second-process-compatible accepted run exists.

## Delivered

- `src/llm_kernel_bakeoff.rs`:
  - typed `SQK1` file, header, record, lane, tensor, and representation
    structures;
  - exact 100-byte/40-byte framing, two-bit packing, activation generation,
    trailing SHA-256, and fail-closed parsing/serialization;
  - canonical artifact generation from the pinned local SmolLM2
    `model.safetensors` plus the existing K5 quantizers for the three frozen
    layer-0 tensors, both group sizes, and actual/balanced lanes;
  - matched dense, lookup, additive-LUT, packed-bitplane-additive, axis-alias,
    interaction, and materialize-then-dense kernels with a safe vector seam via
    `pulp`;
  - deterministic statistics, MAD/noise/dominance logic, and held report
    acceptance boundaries.
- `src/bin/llm_kernel_bakeoff_report.rs`: report CLI with default
  accepted-matrix mode and explicit `--quick` bounded diagnostic mode over the
  smallest actual-lane warm-cache steady-state slice, plus
  `--reproduce-against REPORT.txt` for second-process admission.
- `tests/llm_kernel_bakeoff.rs`: byte-exact SQK1, activation, packing, parser,
  kernel, alias, malformed-input, dominance, and admission-boundary coverage.
- ignored canonical artifact custody at `target/research/llm-kernel-bakeoff/`.

## Measured disposition

- the retained identity-matched pair disagrees on eight of 96 additive
  nondominance directions, so the full matrix is held;
- 11 g64 warm-cache `ADD-LUT` lanes are nondominated in both processes and form
  a conditional targeted-follow-up hypothesis;
- no packed-bitplane additive lane remains nondominated in both;
- any claim that additive is faster than the strongest conventional packed
  controls;
- any model-quality, end-to-end inference, ISA, device, or novelty promotion
  beyond the bounded CPU-reference implementation.

## Exit gate

- all repository validation gates pass;
- a release-mode accepted report is retained under `target/research/`;
- a second independent process reproduces the same additive-control direction;
- no unresolved critical or major post-implementation finding remains.

Implementation and the two-process measurement are complete. The measured
evidence gate remains held by a reproduced direction mismatch.
