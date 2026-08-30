# ROOT-13 Findings

## From: NIST lookup source sweep, 2026-08-30

F-01. ROOT needs evidence cards before it needs automation. A stable manual
record format prevents premature scraping and unclear provenance.

F-02. Cr and Cu should be labeled as neutral spectra/species: `Cr I` and
`Cu I`. This avoids silently mixing neutral atoms and ions.

F-03. NIST handbook rows are useful compact evidence, but they should be
labeled as handbook summaries. ASD forms are the stronger workflow endpoint
for levels and lines.

F-04. The Cr handbook table reports Cr I with ground-state shell occupancy
including `3d^5 4s` and a ground term/level. This supports ROOT-12's chromium
reference configuration claim at draft level.

F-05. NIST Cu ionization data reports Cu with ground shells `[Ar]3d^10 4s`.
This supports ROOT-12's copper reference configuration claim at draft level.

F-06. The next step is not another exception mnemonic; it is a repeatable
record that says exactly what source was consulted and what fields were used.

## Blocking Items

- B-01. Resolved for draft stage: define evidence-card template.
- B-02. Resolved for draft stage: add Cr I and Cu I draft evidence cards.
- B-03. Deferred: screenshot/saved-output archive.
- B-04. Deferred: machine-readable schema.

## Ready To Draft

ROOT-13 can be a protocol paper. It should remain modest: evidence records
support specific claims; they do not explain all many-electron behavior.
