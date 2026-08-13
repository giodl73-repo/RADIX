# Bounded Lazy View Reference Wave

Goal: implement finite LRU secondary views and preserve their locality,
thrashing, eviction, invalidation, bypass, and occupancy behavior.

| Stage | Status | Result | Next |
|---|---|---|---|
| Capacity zero | implemented | misses reconstruct and bypass; no retained slices | baseline retained |
| Positive capacity | implemented | deterministic LRU complete slices | policy comparison |
| Exhaustion | complete | 38,400 capacity-policy traces match eager semantics | longer workloads |
| Reuse | implemented | one miss then repeated hits within working set | phase sweeps |
| Thrashing | implemented | oversized alternating set misses and evicts | alternative policies |
| Writes | implemented | invalidation and allocation distinct from eviction | fault/concurrency later |
| Winner | none | capacity/locality tradeoff remains unweighted | sourced architecture |

No LRU optimality, automatic-policy, atomicity, crash, runtime, physical,
reduced-defect, capacity, or novelty claim is authorized.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
