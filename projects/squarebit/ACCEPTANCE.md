# SQUAREBIT state representation experiment acceptance

## Promise and scope

Run fixed workflow and graph inputs through packed rows and bit planes, then compare output state and logical access counts.

[Experiment quickstart](README.md) · [Fixture source](tests/state_bakeoff.rs)

Run from the repository root:

    cargo test --locked --manifest-path projects/squarebit/Cargo.toml --test state_bakeoff

## Verification

| Requirement | Fixture and exact steps | Expected outcome | Observed outcome and evidence |
| --- | --- | --- | --- |
| One useful task | Run the retained eight-item workflow and graph fixtures. | Both layouts return the same states. The workflow records 1 row read or 4 plane-word reads. | The [fixed comparison](tests/state_bakeoff.rs) passed. |
| One failure and recovery | Run the missing-frontier fixture, then the valid path-graph fixture. | Each lowering rejects the invalid frontier with `FrontierNotVisited`. The valid input produces equal states across layouts. | Both cases passed as separate test fixtures. |
| Delivery-specific check | Run the whole locked `state_bakeoff` suite from the repository root. | All six tests pass, including both small-state oracle comparisons. | 6 passed. The Windows linker emitted LNK4098 warnings. |

Tested revision: 0cd20596908f9ed590eb476c43269cef2eb6c3ca
Environment and tool versions: Windows, locked Cargo dependencies.
Reviewer and review date: Automated verification run by Codex, December 9, 2026.
Decision and open evidence: The listed fixtures passed. This record applies to the named workflow and tested revision.
