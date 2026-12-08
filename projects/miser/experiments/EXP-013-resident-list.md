# EXP013: keyed resident-list allocation

Question: does reusing resident-list rows and removing per-row Dataset callbacks
reduce peak whole-browser private bytes while preserving all UI/data behavior?
Source inspection finds full list replacement on each updateState and callbacks
capturing datasets with package buffers. This suggests transient DOM/closure
allocation, not a proven persistent leak. Retained old buttons in a functional
probe are an artificial observer, not evidence that users retain those nodes.

Candidate: keep at most the current eight revision-keyed row records, release
removed records, update changed text/disabled properties, preserve order, and
use one delegated click handler resolving the current map. Data retention,
source exports, engine, package corpus, queries and launch settings stay fixed.

Primary criterion: at least10MiB lower peak private bytes in each independent
opposite-order pair, control/candidate/candidate/control, with the original full
75-package/eight-window/two905/332imports/20-query/restart workload. No forced GC,
UI hiding, baseline subtraction, dropped phases or launch changes. Preserve all
raw samples and failures. A smaller DOM mutation count alone is not a memory win.
The fixed250MiB whole-browser gate and timing criteria are unchanged.

Control is retained EXP011 Windows sparse artifactc92d4e00. Candidate keeps exact
WASM, bindings, styles, fixture payloads and all other executable modules; only
main.js and provenance/shell metadata may differ. Record clean candidate source,
source/input/tool/artifact hashes and exact differing files. Verify the default
backend frontend too; the UI change applies to both storage selections.

Before resource interpretation, actual owned-browser checks cover row identity
and mutations during repeated queries, same-revision refresh, nine-window eviction,
selection with exact source export, removed-button callback ownership, unload to
empty, and existing offline/viewport/keyboard/AX/catalog/persisted/PDF regressions.
If primary criterion fails, retain negative/mixed evidence and do not claim whole-
browser savings. Review all six roles, update MISER-011 and keep Android deferred.
