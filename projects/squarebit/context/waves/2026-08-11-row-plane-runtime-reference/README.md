# Row/plane runtime bakeoff reference wave

WP-SQ-072 implements the bounded Rust runtime reference frozen by WP-SQ-071.

- [Work package](WORK-PACKAGE.md)
- [Role review](ROLE-REVIEW.md)
- [Specification](../../../specs/ROW-PLANE-RUNTIME-BAKEOFF.md)

The implementation now provides:

- exact 128-item packed-nibble rows, four `u128` planes, and an eagerly
  coherent dual owner in `src/row_plane_runtime.rs`;
- deterministic sparse/medium/dense fixtures, frozen row/plane phase counts,
  exact conversion footprints, allocation-free fixed-layout opposite-view
  work, and eager-dual coherence checks outside timing;
- a benchmark/report CLI in `src/bin/row_plane_runtime_report.rs` with bounded
  `--quick` diagnostics and `--reproduce-against REPORT.txt` second-process
  admission checks that bind executable bytes, build configuration, host, and
  the frozen work matrix.

The final identity-matched release pair classifies adaptive selection as a
**null result**. Selected remains nondominated on both owner fixtures at every
density, but records zero strict phase-shift wins over both fixed layouts.
