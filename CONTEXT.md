# OXIGEN Context

OXIGEN is an experimental Developer & Agent Platform project. Canonical checkout:
TRACKER's `repos/tools-infra/oxigen`. Repository identity:
`giodl73-repo/OXIGEN`; branch `main`; initial remote visibility private.

## Operating model

- AGENTS is the startup router; README describes present capability.
- PRODUCT_PLAN owns candidate direction, not a settled language design.
- docs/vtrace records the foundation baseline, future requirements, and evidence.
- context/waves records actual execution; .roles and .pitfall guide review.
- The initial scope is docs and evaluation design. Do not add a compiler, Cargo
  workspace, runtime, or public API merely to make a scaffold appear executable.
- Compare direct Rust, Rust plus libraries/derives/lints, and a syntax prototype.
  A library-only result or stopping the language experiment is acceptable.
- Same-agent role simulation must be labeled. It is not independent review.
- Open pitfalls remain open until implementation and independent evidence justify
  a stronger status. Documentation validators do not prove language soundness.

## Validation and source custody

Run `pwsh -NoProfile -File tools/check-foundation.ps1` and `git diff --check`.
Official ROLES/PITFALL checkers can be supplied from separately installed copies;
the normal repo check must work without TRACKER.

Only original technical docs and scripts are included. Imported source, model
transcripts, private audits, and datasets need separate provenance and rights
review. Current MIT scope is in docs/LICENSING.md. Keep remote private until an
explicit publication decision and source/claim review.

## Change discipline

Follow docs/vtrace/CHANGE_CONTROL.md. Each stage is drafted and reviewed before
the next stage. Record remaining questions against a named stage or work package.
Do not turn VTRACE work packages or readiness records into product CLI commands.
