# MISER membership and acceptance

The host owns this record. Follow the [project entry point](../miser/README.md)
and use the project review panel for verification and readiness decisions.

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
|---|---|---|---|
| One useful task | From `projects/miser`, run `cargo run --locked -- check .`. | The check completes with a repository verification result. | Passed. The command verified repository references, experiment schemas, task IDs, and the generated tracker. |
| One failure and recovery | From RADIX, run `cargo run --locked --manifest-path projects/miser/Cargo.toml -- validate-report projects/miser/evidence/absent-report.json`. Repeat with `projects/miser/evidence/exp001-sparse-windows-001.json`. | The missing input is rejected and the corrected report can be validated. | The missing path exited 1. The documented report exited 0 and passed structural and semantic-parity validation. |

Tested revision: RADIX `f6db1386d443b2b5321614cf3882b20e83fa2`.
Reviewer and review date: Automated portfolio check, 2026-12-13.
Decision and open evidence: The retained report passed validation. Its
measurements remain outside the scope of the report validator.
