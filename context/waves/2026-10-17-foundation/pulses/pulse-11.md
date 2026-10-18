# Pulse 11: additive actual-consumer read API

Scope: move the shared borrowed-read boundary into actual IceLines core without
switching repository ownership. PR #111 implements SeasonStatsRead, common catalog
read/sort/boolean filters and existing-API delegation. Computed helpers remain
core-owned through a private blanket extension. No formula fork in MISER.

Status: local checks pass, public PR/CI open. Evidence: evidence/ICELINES-READ-FACADE.md.
An independent clean pre-production-edit oracle freezes 108 x 288 catalog values,
complete orderings and eight filter vectors. Split-storage/dynamic readers match.
1,430 selected native tests/docs, Clippy/fmt, all-native-workspace and browser-target
compilation pass. Initial disk-full attempt and symbol-free recovery are retained.

MISER-010 stays in progress. Next actual mutable-reader/catalog/query integration,
then full backend/API/native/WASM/export/revision/browser gates. No production
backend switch, merge/deployment, memory result or resource waiver in this pulse.
