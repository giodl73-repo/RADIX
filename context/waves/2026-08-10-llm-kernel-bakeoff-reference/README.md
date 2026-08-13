# LLM low-bit kernel bakeoff reference wave

WP-SQ-068 implements the bounded Rust x86-64 AVX2 kernel-bakeoff reference
frozen by WP-SQ-067.

- [Work package](WORK-PACKAGE.md)
- [Role review](ROLE-REVIEW.md)
- [Specification](../../../specs/LLM-KERNEL-BAKEOFF.md)

The implementation now provides:

- canonical `SQK1` artifact generation and validation for the four frozen
  actual/balanced `g32`/`g64` lanes;
- matched dense, lookup, additive, bitplane, interaction, and
  materialize-then-dense kernels under the repository's `unsafe`-free rule;
- a deterministic benchmark/report CLI in
  `src/bin/llm_kernel_bakeoff_report.rs`, including `--quick` held diagnostics
  and `--reproduce-against` second-process admission checks that require the
  same compiled release executable bytes and normalized build configuration on
  both launches.

The final identity-matched release pair is retained and the wave remains
**held** because eight additive nondominance directions changed across
processes. Eleven g64 warm-cache `ADD-LUT` lanes survived both as conditional
follow-up evidence; no packed-bitplane additive lane did.
