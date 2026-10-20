# Pulse21: full-workload allocator lifetimes

EXP016 retains two failed-after8 captures and two complete75-package diagnostics.
The latter have18 successful phase/GUID/PID-linked dumps and no trace loss. cc
accounting fluctuates rather than steadily accumulating; native allocator roots
are higher near the first8-window than after75. Loading/eviction buffer lifetimes
remain next, with no Rust ownership or CSS causality claim.20 tests and exact
legacy replays pass.32 raw/source/guard archives survive, including all failures.
No product change or normal250MiB acceptance. Android/private Linux remain pending.
