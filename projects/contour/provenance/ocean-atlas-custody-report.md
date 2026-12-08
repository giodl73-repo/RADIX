# Planetary Fluid Atlas Custody Report

**Source repository:** `C:\src\rmm` / RESONANCE

**Frozen commit:** `864b7e6e77dde2ddb66a4a09e090bfd6c6d0b762`

**Commit subject/date:** `research: freeze planetary fluid atlas`, 2026-08-13

**Generated:** 2026-08-13

**Migration status:** blocked; no atlas bytes copied

## Boundary correction

The previously repeated phrase “227-file, 16.3 MiB verification chain” joined
two different boundaries:

| Boundary | Files | Bytes | Custody meaning |
|---|---:|---:|---|
| Git tree under `research/planetary-fluid-atlas/` | 158 | 16,368,726 | reproducible from the frozen commit |
| ignored local `data/` directory | 34 | 109,539 | independently bundled; absent from the commit and not yet admitted |
| ignored `analysis/__pycache__/` | 35 | 408,588 | regenerable Python bytecode; exclude |
| combined local inventory | 227 | 16,886,853 in Git bytes plus local-only bytes | not a single frozen Git boundary |

Working-tree text files occupy slightly different bytes because Git checkout
line-ending conversion is not blob identity. The manifest therefore hashes raw
Git blobs for the tracked 158 and filesystem bytes only for the 69 ignored
files.

## Generated records

- [`ocean-atlas-file-manifest.csv`](ocean-atlas-file-manifest.csv) gives every
  one of the 227 observed files a class, SHA-256, custody state, and disposition.
- [`ocean-atlas-dependencies.csv`](ocean-atlas-dependencies.csv) records 533
  discovered link, import, package, and license edges.
- [`../tools/build-ocean-manifest.ps1`](../tools/build-ocean-manifest.ps1)
  rebuilds both records from raw Git blobs and the explicitly identified local
  ignored directories.
- [`pfa-local-data-bundle-receipt.md`](pfa-local-data-bundle-receipt.md)
  records an independently hashed 34-member custody bundle.

## Inventory dispositions

| Disposition | Files | Meaning |
|---|---:|---|
| preserve frozen candidate | 59 | eligible only after the graph and license gate close |
| preserve and replay before admission | 62 | generated results/fixtures require parity |
| preserve for test parity | 17 | test behavior must survive migration |
| preserve then adapt in Pulse 05 | 18 | source method code remains byte-frozen before edits |
| preserve and resolve environment | 2 | two intentionally separate pinned environments |
| byte-custodied but block admission pending rights | 34 | ignored data/contracts are preserved independently but remain outside the source commit |
| exclude and regenerate | 35 | Python bytecode is not evidence or source |

The two requirement sets are intentionally separate: altimetry retrieval uses
Python 3.12 with NumPy 2.5.1; the Case 01 analysis records NumPy 2.4.1 and its
own packages. They must not be merged into one environment lock.

## Dependency state

| Resolution | Edges | Disposition |
|---|---:|---|
| internal at frozen commit | 191 | reproducible |
| local ignored, not commit-custodied | 19 | P1 migration blocker represented by the 34-file data boundary |
| repository-external to atlas | 8 | preserve exact reference; includes root MIT license, fluid method, and discover/spec records |
| external links | 89 | reference locators only; no claim of byte custody |
| declared external packages | 14 | retain the two separate environment contracts |
| Python runtime/package imports | 212 | resolve during Pulse 05 environment replay |
| unresolved | 0 | no unexplained path remains |

The scanner covers Markdown links, Python imports, requirement files, and the
root license. Runtime-opened paths must still be exercised during replay; this
static graph is not a substitute for executing tests.

## Freeze-receipt cross-check

All four SHA-256 values named by upstream
`CASE-01-FREEZE-RECEIPT.md` match current bytes:

- the preregistration and Figure 4 match frozen Git blobs;
- `data/kuroshio-case-manifest.csv` and
  `data/kuroshio-diagnostic-schema.csv` match local files, but those two files
  are ignored and absent from the frozen commit.

This verifies present byte identity without repairing source custody.

## Blocking conditions

1. The 34 ignored `data/` contracts now have an independently preserved byte
   bundle; explicit authorship and rights confirmation is still required before
   case admission.
2. The root MIT license must accompany any substantial copied code or docs;
   mixed observational/derived data still requires file-level rights review.
3. The eight cross-atlas repository references must remain resolvable or be
   replaced by explicit provenance references at migration.
4. Pulse 05 must replay both environments and discover runtime file opens before
   generated outputs are admitted.

Until conditions 1–3 close, Pulse 05 may plan parity but must not migrate the
atlas chain. Negative or blocked custody is a valid result and does not change
the scientific evidence ceiling.
