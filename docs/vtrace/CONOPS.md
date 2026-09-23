# Concept of Operations

Status: planned experiment workflows; only repository onboarding exists.

| Scenario | Actor and trigger | Inputs and normal path | Failure path | Output and handoff |
|---|---|---|---|---|
| OX-C-01 | Maintainer adds a constrained field | Same task in three arms; construct, mutate, serialize, decode | Invalid input must fail without yielding a checked value | Diff and independent tests to value reviewer |
| OX-C-02 | Library author changes a pipeline stage | Edit transition and payload; build native caller | Illegal order/reuse rejected; failure ownership explicit | Compile and behavior results to semantics reviewer |
| OX-C-03 | Runtime author cancels a parent | Start waiting child; cancel and observe termination | Timeout or live child is a failed trial, not closure | Teardown evidence to lifecycle reviewer; conditional later work |
| OX-C-04 | Adopter evaluates a proposed syntax | Read generated output and diagnostics; perform maintenance edit; remove tool | Cost regression, opaque output, or broken ejection narrows/rejects candidate | Matched report to owner; no automatic adoption |
| OX-C-05 | Contributor enters repository | Read README/AGENTS, run foundation check, find next pulse | Missing link or unrun gate remains visible | Foundation readiness only |

Tasks and rights must be frozen before comparative runs. Native-only tasks can
be explicit exclusions; they must not silently disappear from the denominator.
No live model, network provider, product mutation, or consumer rollout is needed
to complete this foundation. A future experiment specifies its own input custody.
