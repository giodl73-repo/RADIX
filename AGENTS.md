# OXIGEN Agent Instructions

Read [CONTEXT.md](CONTEXT.md), [README.md](README.md), [PRODUCT_PLAN.md](PRODUCT_PLAN.md),
and [PHASES.md](context/waves/PHASES.md) before work.

Read the active wave and pulse, [VTRACE](docs/vtrace/README.md), relevant
[specifications](specs/README.md), [.roles](.roles/ROLE.md), and
[PITFALL](.pitfall/PITFALL.md) before changing scope, semantics, or claims.

Validate with `pwsh -NoProfile -File tools/check-foundation.ps1` and
`pwsh -NoProfile -File tools/test-foundation.ps1`, then `git diff --check`.
Product Rust gates apply only after product code exists.

Keep portfolio sequencing and submodule snapshots in TRACKER. Child commits
and pushes precede TRACKER gitlink updates. Do not introduce TRACKER-relative
build dependencies. Preserve unrelated work.
