# Ocean Atlas Manifest Review

**Artifacts:** file manifest, dependency graph, custody report, builder

**Pulse:** Foundation and Custody 04

**Roles:** Source & Provenance Custodian, Future Maintainer, Observation
Operator Steward, Statistical Falsification Auditor

**Verdict:** `COMPLETE-BLOCKED-FOR-MIGRATION`

## Findings

| ID | Role | Severity | Finding | Disposition |
|---|---|---|---|---|
| OAM-01 | Source & Provenance Custodian | P1 | Thirty-four ignored `data/` files are present locally but absent from the frozen commit; 19 tracked documents depend on them. | Byte risk resolved by a verified independent bundle. Migration remains blocked pending explicit authorship/rights confirmation. |
| OAM-02 | Source & Provenance Custodian | P2 | The prior “227 files / 16.3 MiB” statement conflated Git blobs, ignored data, and bytecode. | Corrected to 158 tracked + 34 ignored data + 35 excluded cache with separate byte totals. |
| OAM-03 | Source & Provenance Custodian | P2 | Repository-root licensing and seven cross-atlas references sit outside the directory boundary. | Added explicit dependency edges; MIT notice and exact references are migration prerequisites. |
| OAM-04 | Future Maintainer | P2 | A prose-only inventory could not be regenerated or checked for omitted candidates. | Added a repeatable builder and CSV manifests with 227 unique dispositions. |
| OAM-05 | Future Maintainer | P3 | Static link scanning cannot see every runtime-opened fixture. | Pulse 05 replay must trace runtime opens before generated-output admission. |
| OAM-06 | Observation Operator Steward | P2 | Local schema and observation-matrix files are part of the measurement contract but not source-custodied. | Kept inside the P1 block; no observation result may migrate without them. |
| OAM-07 | Observation Operator Steward | P3 | External catalog and DOI links are locators, not immutable data receipts. | Classified 89 edges as external and not byte-custodied; evidence ceiling unchanged. |
| OAM-08 | Statistical Falsification Auditor | P2 | Merging retrieval and analysis requirements would silently change NumPy and Python environments. | Preserve two isolated environments and replay separately in Pulse 05. |
| OAM-09 | Statistical Falsification Auditor | P3 | Generated figures/results could be mistaken for independent evidence merely because their bytes are frozen. | All 62 generated artifacts require replay before admission. |

## Fixed point

No finding is hidden or averaged away. P2 findings are repaired in the manifest
and report; P3 findings have explicit Pulse 05 gates. OAM-01's byte-preservation
risk is resolved, but its rights branch remains a genuine P1 for admission, so
the pulse is complete as an inventory while migration remains blocked. No
source or result file was admitted to a case.
