# CONTOUR membership and acceptance

The host owns this record. Follow the [project entry point](../contour/README.md)
and use the project review panel for verification and readiness decisions.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | From the [ocean and gas-giant case](../contour/cases/ocean-gas-giants/README.md), open the [A01 atlas](../contour/cases/ocean-gas-giants/A01-EXAMPLE-ATLAS.md) and compare its river and gas-giant cards. | Identify how the cards describe the patterns and the comparison's evidence ceiling. | The river card describes boundary-led secondary flow. The gas-giant cards describe zonal jets and observation surfaces. The atlas labels the comparison L2. |
| One failure and recovery | Test the inference that a helical river-bend cell is a small zonal jet. Follow the failure note in the river card back to the evidence ceiling. | The reader can identify why a shared visual feature cannot establish a shared mechanism. | The river card explicitly rejects the inference from rotation alone. The atlas reserves further claims for comparison and validation. `tools/validate-repo.ps1` passed 48 required paths, 12 role documents, and 87 Markdown files. |

Tested revision: RADIX `89b21e5ab4a6d441b294ee22270b17325eb3e2c7`, project tree `fe86384deb378b008a1af7ef04e8377e1051909b`.
Reviewer and review date: Source walkthrough and automated PowerShell checks, December 16, 2026 UTC.
Decision and open evidence: The source walkthrough and structural validator passed. Empirical promotion, mechanistic equivalence, and held-out validation remain open.
