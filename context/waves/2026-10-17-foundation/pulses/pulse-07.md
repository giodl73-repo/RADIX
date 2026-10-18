# Pulse 07: typed sparse rows, native indexed-store prototype

Question: does moving actual optional SeasonStats payloads into separately typed
tables reduce total indexed-row-store allocation, including lookup functionality?
Falsification: equivalent stores fail field/JSON/query parity, or sparse storage
does not improve the retained-byte metric for the measured occupancy.

EXP-004 / MISER-010 starts with a private native prototype, pinned actual types
and real base rows. Rich and all-fields stress enrichment is synthetic and must
be labeled separately. Both arms own identical cloned row contents and a complete
key-to-row HashMap. This deliberately standardizes stint clone capacity; it is
not the production repository or a measurement of builder spare capacity.

Measure direct construction, borrowed indexed/sorted queries, serialization, and
conversion with both stores simultaneously alive. Preserve all 75 packages in
preflight parity; measure the same first-eight row set in each isolated sample.
Use alternating fresh processes, full-field equality and full JSON comparison.
Keep original widths/missingness. No consumer adoption, API changes, WASM/browser
acceptance, actual rich-report-loader claim, or 250 MiB criterion change.

Measured: evidence/EXP-004.md and exp004-sparse-windows-001.json. Base retained allocations fall 63.59%; synthetic rich 25.27%; dense stress rises 23.01%. Rich-query median rises about 25% in five noisy pairs. MISER-010 stays in progress for actual rich inputs, API/update seam, native/WASM consumer parity. PR #110 CI is green, still open.
