# OXIGEN membership and acceptance

The host owns this record. Follow the [project entry point](../oxigen/README.md)
and use the project review panel for verification and readiness decisions.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | Open Checked values in the [evaluation design](../oxigen/docs/vtrace/DESIGN.md#checked-values) and trace OX-WP-002. | The design identifies which operations must enforce the proposed predicate and how failure will be checked. | The design names constructors, mutation, and deserialization as enforcement paths and includes boundary inputs, invalid decoding, and native escape paths. |
| One failure and recovery | Consider a predicate annotation with no enforcement, then return to the documented checked-value path and run the two foundation scripts. | An unenforced annotation provides metadata. The source checks distinguish invalid inputs from a supported foundation. | The design explicitly classifies the annotation as metadata. `tools/check-foundation.ps1` accepted the document set and `tools/test-foundation.ps1` passed nine cases, including rejecting missing files and broken or out-of-root links. |

Tested revision: RADIX `89b21e5ab4a6d441b294ee22270b17325eb3e2c7`, project tree `4e11e66b1eb298c59a60d9eb33ddb8c45da7a2d1`.
Reviewer and review date: Source walkthrough and automated PowerShell checks, December 16, 2026 UTC.
Decision and open evidence: The walkthrough and foundation checks passed. Constructor predicates and performance comparisons still require a product implementation and independent oracles.
