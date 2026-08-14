# Fluid Method Parity Review

**Artifacts:** 39-file manifest, source replay receipt, Pulse 05 contract

**Roles:** Geophysical Fluid Dynamicist, Dimensional & Numeracy Editor,
Statistical Falsification Auditor, Source & Provenance Custodian, Future
Maintainer

**Verdict:** `PARITY-BASELINE-ACCEPTED; MIGRATION-GATED`

| ID | Role | Severity | Finding | Disposition |
|---|---|---|---|---|
| FMP-01 | Geophysical Fluid Dynamicist | P2 | A regime-number calculator could be presented as a mechanism test. | Evidence ceiling is fixed: matched nondimensional regime is not matched mechanism; case diagnostics remain required. |
| FMP-02 | Dimensional & Numeracy Editor | P2 | Adaptation could change signs, units, planetary rotation assumptions, or interval behavior. | Preserve exact source first and require 28/28 parity before rewriting. |
| FMP-03 | Statistical Falsification Auditor | P2 | Generated precision output could be admitted without reproducing its inputs and seed contract. | Generated planning output is replay-only, not method-core evidence. |
| FMP-04 | Statistical Falsification Auditor | P3 | The suite does not test `audit_event_manifest.py`. | Resolved with a separate CONTOUR test using pinned NumPy/xarray/SciPy; frozen upstream remains unchanged. |
| FMP-05 | Source & Provenance Custodian | P1 | Method narrative links depend on atlas contracts whose byte custody is closed but rights are not confirmed. | The independent code/test/input core may migrate under the commit's MIT license; atlas-linked narrative remains blocked. |
| FMP-06 | Future Maintainer | P2 | A passing current working tree would not prove frozen-source parity. | Replay used a temporary extraction from the exact commit; all 39 raw blobs have receipts. |

The source parity baseline and independent method core reach a fixed point: all
P2/P3 findings are resolved. FMP-05 remains a P1 only for atlas-dependent
narrative and case admission, not for the byte-identical neutral method core.
