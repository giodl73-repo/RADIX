# EXP010: actual BrowserEngine sparse ownership

Hypothesis: a separate compact prepared-season owner reduces actual BrowserEngine
requested allocations while retaining all browser queries, serialization and
window lifecycle semantics. Falsified by any changed result, export, detail,
revision, metadata, failed-refresh state or residency sequence, or by no observed
scoped allocation benefit. Dense report regression remains a separate risk.

Compare original PR112 engine, new default inline engine, and opt-in sparse engine.
Do not silently change the default backend. Existing StatsRepository remains the
full roster/Tier2/LRU owner; the new prepared-package type intentionally omits those
unused structures. Their absence contributes to scoped savings and must be named.

Use identical locked non-consumer versions, explicit local consumer bindings and
source/feature/manifest/lock/executable hashes. Native profiles match across variants.
All75 authenticated source buffers and report/query requests are prepared outside
owner scopes. Measure actual first-eight and full75 construction retained/peak
requested bytes; separately measure 20 actual query+serialization scratch scopes.
Query scope returns only a fixed-size digest, with zero retained heap expected.

Separate semantic replay: all75 loads, 20 query profiles spanning all browser sorts,
all returned player details, metadata/canonical exports/revisions, two local imports,
failed refresh preservation and resident reselection. Compare complete result hashes,
row counts and residency sequences against the unchanged original engine.

Repeat native fresh-process samples in alternating variant order; retain raw samples,
including any regression. Time is diagnostic only, without a speed claim. Requested
allocations are not RSS, WASM linear memory or whole-browser memory. Native/WASM
compile/test and actual WASM replay remain separate gates. Full browser OS workload,
fixed250MiB target and physical Android acceptance are not waived.
