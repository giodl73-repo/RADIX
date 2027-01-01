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

## TENSOR chapter and replay

On base `cb6f98b`, TENSOR joined the source catalog. The [acceptance record](../../../projects/acceptance/tensor.md) records the point-counting replay, invalid-input recovery, and pending preprint and Lean review.

### TENSOR three-volume teaching and reading review · 2026-12-31 UTC

Local bases were RADIX `cb6f98befcb150b4ae94f54240eb1e13a516e146`,
OCTAVO `f082e70f343b84e9c3e1979bc5f086f1f0eece4a`, FOLIO
`a478972b7331df21e62869e2b3646e54d9085efc` and gln
`9924a353b78b2920c20fdf585ae0e302d6206451`. See the
[acceptance record](../../../projects/acceptance/tensor.md) for the exact
export commands, file fingerprints and release boundaries.

From `projects/tensor`, `py -3.12 check_lessons.py`, `py -3.12 check_study.py`,
`py -3.12 verify_examples.py` and `py -3.12 package_course.py` passed. All
300 lesson scorecards and 300 worked checks passed. The guides cover 300
concepts, 30 units and a 28-lesson tensor sequence. The offline package
repeated byte-for-byte and opened in an offline browser.

`node check_tensor_labs.cjs C:/src/FOLIO "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe"`
checked 258 states, reset and script-free diagrams.
`py -3.12 check_publication.py --drive-folder C:/src/OCTAVO/.local/tensor-drive/TENSOR --catalog C:/src/OCTAVO/catalog/tensor/reading.json`
verified 632 works and 2,476 asset bindings. All 32 routes and 1,896 portable
reading views passed the local browser review. FOLIO passed `npm.cmd test`
(119), `py -3.12 -m unittest test_drive_markdown` (6) and two portable
reader regression tests. `git diff --check` passed in all three edited
repositories.

Classroom outcomes, specialist theorem review, Lean compilation and axiom
inspection, physical Android testing and mounted Drive verification remain
open. This is a local edition. No remote publication was performed.

### TENSOR Volume IV and the proof path · 2026-12-31 UTC

Local bases were RADIX `cb6f98befcb150b4ae94f54240eb1e13a516e146`,
OCTAVO `f082e70f343b84e9c3e1979bc5f086f1f0eece4a`, FOLIO
`a478972b7331df21e62869e2b3646e54d9085efc` and gln
`9924a353b78b2920c20fdf585ae0e302d6206451`. The
[acceptance record](../../../projects/acceptance/tensor.md)
includes the capture, export, print and preview commands plus exact file digests.

From `projects/tensor`, `py -3.12 check_lessons.py`, `py -3.12 check_study.py`,
`py -3.12 verify_examples.py` and `py -3.12 package_course.py` passed.
All 400 lessons and worked examples cleared the checks. The new volume
contains 100 lessons, 100 worked refreshers, 15 experiments and a 16-step
proof path. The new editorial scores averaged 29.01/32. The 456-file
offline ZIP repeated byte for byte at SHA-256
`eea4724cc9a9ed86558704c7ffedd5942aca28412cbd7b6aad2ac82fd57b3406`.

```powershell
node check_tensor_labs.cjs C:/src/FOLIO "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe"
node check_study_browser.cjs C:/src/FOLIO "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe"
py -3.12 proof_handout.py --fonts C:/Windows/Fonts
py -3.12 check_publication.py --drive-folder C:/src/OCTAVO/.local/tensor-drive/TENSOR --catalog C:/src/OCTAVO/catalog/tensor/reading.json
node check_folio_browser.cjs C:/src/FOLIO "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe" C:/src/OCTAVO/.local/tensor-drive/TENSOR C:/src/OCTAVO/catalog/tensor/reading.json
```

Checked 1,586 lab states, both paths with scripts enabled and disabled,
the printed student page and key at 47, 843 works and 3,335 asset bindings.
The local browser review covered three modes and all 43 route checklists.
All earlier IDs and route orders were preserved. `git diff --check` passed
in RADIX, OCTAVO and FOLIO.

Classroom trials, independent theorem and preprint review, the Lean build
and axiom report, physical Android testing and a mounted Drive readback
remain pending. No remote publication was performed.

## TENSOR standalone course handoff · 2027-01-01 UTC

AI-assisted workspace, browser and source-rights review on RADIX
`0e819cb4e4022169713de5ce76a2aba179b97bd1`, the four-book edition
from PR 20. Leave the catalog path, original release commands, scorecards,
reading identities, licenses and 400 lesson pages in place. The
[standalone repository](https://github.com/giodl73-repo/TENSOR)
owns subsequent work. The [course history](https://github.com/giodl73-repo/TENSOR/blob/main/docs/course-history.md)
records the eight matching source trees.

From the RADIX root, with the host checker from revision
`3b280c9aa7601ad968b5dbcb86b39f5807e3e6a3` and the launcher checkout
at NETWORK `49c349771a68226af35199b2ec073d665311a5fd`, run

    py -3.12 -X utf8 projects/tensor/count_points.py 5 7 13
    py -3.12 -X utf8 projects/tensor/package_course.py
    py -3.12 -X utf8 ../tracker/scripts/check-project-hosts.py .
    py -3.12 -X utf8 ../tracker/scripts/check-project-hosts.py --launcher ../network@49c349771a68226af35199b2ec073d665311a5fd .
    git diff --check

All three counts were eight. Traces were −2, 0 and 6. The original
four-book build passed 400 lesson reviews, 400 examples, 449 pages,
7,217 local links and 400 concepts. All 456 archive entries read back.
The RADIX catalog contained six named projects. The old NETWORK launcher
at `97054aadc0b1b1dd2f67b15220800e908cc3efaa` lacked the TENSOR row.
The updated launcher matched all six entries and retained the RADIX source.

TENSOR `b2c097866cfc60cdfaceaca308399d35eed4dbd4` passed the
[hosted checks](https://github.com/giodl73-repo/TENSOR/actions/runs/53102380182).
The public course, lesson 401 and original RADIX directory returned HTTP 200.
The 1,137-entry download matched the independent package byte for byte.
Changing the prime by keyboard in [the public lesson](https://giodl73-repo.github.io/TENSOR/one-curve.html#count)
returned the documented result. See the [acceptance note](../../../projects/acceptance/tensor.md).

The launcher change requires its own deployment. Local browser marks remain
specific to the original origin. Classroom and proof review, physical Android
and mounted reader storage remain separate tasks.
