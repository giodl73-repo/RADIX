# Queue-Slot Lifecycle Bakeoff Wave

Goal: embed guarded axis operations in a real four-state producer/consumer
lifecycle and compare them with exact packed-word CAS.

| Stage | Status | Decision | Next |
|---|---|---|---|
| Lifecycle specification | complete | `00 -> 10 -> 11 -> 01 -> 00` | preserve state ownership |
| Packed CAS model | complete | exact predecessor comparison | canonical software baseline |
| Guarded-axis model | complete | optimized lowering collapses to one exact CAS | physical comparison only |
| Payload handoff | complete | release/acquire state preserves 2,000-item sequence | future bounded queue |
| Native comparison | held | both current models lower to ordinary atomics | future circuit model |

No throughput, latency, energy, fairness, wait-free, or native-hardware claim
is authorized by this wave.

Result: [RESULTS.md](RESULTS.md). Review: [ROLE-REVIEW.md](ROLE-REVIEW.md).
