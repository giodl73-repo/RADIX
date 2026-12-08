# WP-SQ-067: LLM low-bit kernel bakeoff specification

## Objective

Freeze a fair x86-64 CPU benchmark for packed INT2, unrestricted lookup,
additive lookup, conventional bitplane factoring, axis factoring, interaction,
and materialize-then-dense controls before implementing optimized kernels.

## FACES record

- **Frame:** K5 preserved an additive storage-quality tradeoff but did not
  establish runtime value. K7 asks whether the three-value additive metadata or
  three-sum lowering survives strongest packed CPU controls.
- **Audit:** WP-SQ-052 already proves axis factoring and conventional packed
  bitplanes have identical exact arithmetic. WP-SQ-058 supplies actual frozen
  ordinals, metadata, shapes, and the severe quality boundary.
- **Compare:** reuse the repository's typed failures, deterministic reports,
  Pareto rules, and matched null controls. Adapt llama.cpp/bitnet.cpp block
  packing and target-specific benchmarking precedent. Avoid scalar-only
  baselines, operation-count speed claims, and unsupported oneDNN low-bit
  assumptions.
- **Evaluate:** ISA/compiler, architecture, benchmark numeracy, reliability,
  research-integrity, and simplicity lenses require equal layouts, explicit
  preparation, cache lanes, noise guards, and second-process reproduction.
- **Slice:** one AVX2 host, three representative projection shapes, g32/g64,
  actual and balanced indices, one-shot and steady-state modes, accepted output
  plus typed malformed-payload and unsupported-feature failures.

## Deletion target

Delete the remaining inference that three shared coefficient products imply a
CPU speedup. Replace it with measured, target-specific evidence or a retained
null result against the conventional bitplane alias.

## Exit gate

- every kernel and control is frozen before implementation;
- no baseline is weakened by per-weight scalar decode;
- storage and preparation accounting match K5 metadata ownership;
- promotion requires reproducible measured evidence;
- no unresolved critical or major role finding.
