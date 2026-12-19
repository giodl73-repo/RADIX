# Portfolio foundation and project intake

Establish one recognizable home for mathematics, computing experiments, and computational physics while preserving each project's validation, source, and publication contracts.

| Pulse | Scope | Status |
| --- | --- | --- |
| [01](pulses/pulse-01.md) | Workspace governance and imports | Verified |
| 02 | Shared catalog and browser integration | Verify changed routes with the shared launcher |
| 03 | Follow-up consumer compatibility | Check the affected project and its downstream consumers before changing public contracts |

The [review panel](../../../.roles/ROLE.md) owns release and contract decisions. Keep empirical controls, execution budgets, and claims project-owned. Shared governance records the evidence.

## ROOT review metadata

The CHARTER checker now reads the six existing [ROOT role cards](../../../projects/root/.roles/ROLE.md)
with their names, stable slugs, and panel tier. All six passed the metadata check.
The review lenses and their filenames remain as originally defined.

## Project membership contract

On base 409a766fc4f7d4d6ef39dae903529ad81620ba98, the host enabled CHARTER's structural catalog membership
contract. Running the Rust CHARTER check verified all 5
members, including project review ownership and acceptance record paths.
Initial host-owned records link the project entry points and record the
expected task and recovery checks. Runtime evidence and owner readiness
remain governed by the project records.

## Reader entry points

At base `365abd86766263cebb756d51c78f306022ae45ed`, the root README uses the
existing CONTOUR illustration and presents the MISER report-validation task.
Ran `pwsh -NoProfile -File tools/validate-repo.ps1` in CONTOUR. It passed 48
required paths, 12 role documents, and 87 Markdown files. Ran
`cargo run --locked --manifest-path projects/miser/Cargo.toml -- validate-report projects/miser/evidence/exp001-sparse-windows-001.json`.
MISER accepted the report structure and semantic parity. The retained
SQUAREBIT test could not resolve the yanked serde 1.0.229 pin on a fresh build.

## CHARTER source-first acceptance pilot

On RADIX base `f6db138`, the [integration contract](../../../PROJECT_INTEGRATION.md#source-first-experiment-acceptance)
establishes command, fixture, observation, recovery, and interpretation
requirements for source projects. [SQUAREBIT](../../../projects/squarebit/ACCEPTANCE.md)
passed the six fixed-state tests with a retained lockfile. The fresh-checkout
Serde blocker remains visible in its quickstart. [MISER](../../../projects/acceptance/miser.md)
passed its repository check and corrected-path report validation. All five
projects passed CHARTER membership, catalog parity, and mobile launcher
source-entry checks.

## Repository acceptance evidence

The [RADIX acceptance record](../../../ACCEPTANCE.md) records the MISER
missing-path recovery and the locked SQUAREBIT state fixture replay at base
`fafb92bc`. The checks preserve the project-specific bounds on experimental
and measurement claims.

## SQUAREBIT Windows linker runtime

The Windows replay of public base `3a24154d` reproduced LNK4098.
The `tokenizers` default feature `esaxx_fast` enabled the `esaxx-rs`
C++ suffix-array trainer. Its build script selected the static Visual C++
runtime while the Rust test binaries selected the dynamic runtime.
SQUAREBIT loads existing tokenizers, so its dependency now enables
`onig` and `progressbar` explicitly. The lockfile loses only the
optional `cc` edge from `esaxx-rs`.

On Windows with Rust 1.98.0, the locked all-target suite passed 331 tests
without LNK4098. The clean build used CARGO_PROFILE_DEV_DEBUG=0 and
CARGO_INCREMENTAL=0 to fit the local build volume.

    cargo test --locked --manifest-path projects/squarebit/Cargo.toml --all-targets

## ROOT sample packet replay

At `03cdf944`, the [ROOT acceptance record](../../../projects/acceptance/root.md)
verified the 404 recovery path and the exact three-page sample PDF.
The project README links directly to the same tracked packet.

## OXIGEN and CONTOUR source acceptance

At `89b21e5a`, OXIGEN's source walkthrough distinguished enforceable
checked-value design from a predicate annotation. Its foundation check
and nine self-test cases passed. The CONTOUR atlas walkthrough traced a
river and gas-giant comparison to its L2 ceiling and the explicit
failure of the rotation-only analogy. The CONTOUR structural validator
passed. The host records retain the open runtime and empirical gates.
CHARTER cleared six missing items, and all five membership checks passed.

## MISER pitfall evidence

Against `0a4ab677`, the [MISER pitfall register](../../../projects/miser/design/PITFALLS.md)
now points to retained experiments or defines the verification still needed.
All 13 dispositions remain open. The two new test fields describe future
compression and interning checks. CHARTER cleared 12 MISER advisories.

From `projects/miser`, formatting, locked strict Clippy, locked all-target
tests, and `cargo run --locked -- check .` passed. The
`validate-report evidence/exp001-sparse-windows-001.json` command confirmed
the retained synthetic report structure and semantic parity.

## OXIGEN requirement trace

OXIGEN keeps its existing nine requirement-to-spec mappings and places each ID
in a dedicated column. The standalone foundation check and nine self-test cases
passed from projects/oxigen. Product evidence dispositions are unchanged.

## CONTOUR role metadata

Against `884790d2`, all 11 CONTOUR role cards received names and stable
slugs and tiers matching their paths. A local check compared the
metadata with the role index and verified that each card body matched
its original text. The scientific review criteria and claim ceiling are
unchanged. CONTOUR's validator passed with 48 required paths, 12 role docs,
and 87 Markdown files. CHARTER's checker reported zero RADIX findings
with the OXIGEN and CONTOUR changes applied.

## MISER and SQUAREBIT crate roles

At RADIX 7e0ef0b, MISER owns synthetic storage implementations and
SQUAREBIT owns executable reference models. Their native report and
experiment commands use the colocated libraries. Declare implementation
roles in both parent manifests. The two workspaces pass BICK enforcement.

MISER's Store trait serves its own storage implementations. The
mixed-target advisories remain visible while the current commands and
separate research adapters retain their existing entry points.

MISER passed formatting, strict Clippy, locked all-target tests, and the
experiment repository check on Windows.

SQUAREBIT passed its locked all-target tests on Windows with Rust 1.95.0.

### MISER standalone adapter roles

Declare binary roles for the three standalone IceLines adapters using
workspace-local BICK role files. The adapter manifests and lockfiles remain
byte-identical to RADIX main, preserving the manifest inputs that retained
MISER reports hash.

All three workspaces passed locked offline Cargo metadata and BICK
enforcement with CHARTER's workspace role file support.

### Maintained workspace discovery

At RADIX d326e431 and CHARTER 62d6a1d3, the documented BICK discovery
command passed all five maintained workspaces with no blocking findings
or discovery errors. Its manifest exclusion names only
`projects/miser/evidence/exp010-builds`, which contains five retained
experiment manifests with recorded dependencies from the original builds.
Unscoped discovery returned five errors from that directory. The archived
manifests and lockfiles remain byte-identical.
