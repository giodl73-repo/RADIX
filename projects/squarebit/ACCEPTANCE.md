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

## RADIX source-first acceptance replay

At RADIX `f6db1386d443b2b5321614cf3882b20e83fa2`, a fresh checkout
failed dependency resolution for the yanked `serde = "=1.0.229"` pin.
SQUAREBIT's lockfile is ignored by Git. Retrying with the retained local
lockfile and matching manifest passed all six `state_bakeoff` tests, with
the existing Windows LNK4098 linker warning. The retained lockfile's SHA-256
was `3cea5f711936e13667c5174f043121f90f7e426e0f64b7cb73a6fe9eed021cd8`.

The invalid frontier returned `FrontierNotVisited`. On the valid fixtures,
packed rows and bit planes produced equal states. The workflow used one
row read or four plane-word reads. The graph round used 16 row reads and
eight row writes, or three plane-word reads and two plane-word writes.
These are logical access counts on the retained fixtures.

Reviewed by the automated portfolio check on 2026-12-13.

## Locked quickstart repair

The follow-up pins Serde 1.0.228 and tracks the Cargo lockfile. The lock
update changes only Serde, serde_core, and serde_derive relative to the
retained replay lock. A clean detached checkout used its committed
lockfile and passed all six `state_bakeoff` tests. The Windows linker
emitted the previously observed LNK4098 warning.
The full `cargo test --locked --all-targets` suite also passed from the
clean checkout.
