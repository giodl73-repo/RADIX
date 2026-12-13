# RADIX acceptance record

RADIX hosts source-first mathematics and computing experiments. The
[project index](projects/README.md) links each independent workspace.
MISER provides the representative report validation task. SQUAREBIT provides
a second locked fixture check for the retained state-layout experiment.

## Verification

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
| --- | --- | --- | --- |
| One useful task | Run `cargo run --locked --manifest-path projects/miser/Cargo.toml -- validate-report projects/miser/evidence/exp001-sparse-windows-001.json` from RADIX. | The retained sparse-data report passes structure and semantic parity checks. | Exit 0 with structure and semantic parity confirmed. See [MISER acceptance](projects/acceptance/miser.md). |
| One failure and recovery | Repeat the MISER command with `projects/miser/evidence/absent-report.json`, then restore the retained path. | The missing report fails with a file-not-found diagnostic and the retained report validates. | The missing file returned exit 1 with OS error 2. The retained report returned exit 0. |
| Source delivery | Run `cargo test --locked --manifest-path projects/squarebit/Cargo.toml --test state_bakeoff`. | The fixed-fixture assertions pass with the tracked lockfile. | All six tests passed. See [SQUAREBIT's fixture guide](projects/squarebit/README.md). |

Tested revision: RADIX `fafb92bc32ffbbbfabe97d00d7370e0b6775a01f`.

Environment and tool versions: Windows, Rust 1.98.0, with Cargo lockfiles checked in.

Reviewer and review date: Automated portfolio verification, 2026-12-13.

Decision and open evidence: MISER validates report structure and semantic parity. Independent measurement attestation and physical-device evidence remain outside these native fixture checks. See the [integration contract](PROJECT_INTEGRATION.md).
