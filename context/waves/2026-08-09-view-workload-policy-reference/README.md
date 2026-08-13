# View Workload and Policy Reference Wave

Goal: implement declared access families and compare LRU/FIFO over both
orientations and every legal complete-slice capacity.

| Stage | Status | Result | Next |
|---|---|---|---|
| Legacy behavior | implemented | existing bounded API remains exact LRU | compatibility retained |
| LRU/FIFO | implemented | deterministic refresh difference | more policies only if motivated |
| Workloads | implemented | seven cold deterministic families | external traces later |
| Matrix | implemented | both orientations, policies, all capacities | unweighted candidates |
| Semantics | complete | every candidate matches eager state/observations | control retained |
| Winner | none | preferences depend on access and capacity | no selector admitted |

Exact pressure fixture at capacity two:

```text
A B A C A   LRU   2 hits, 3 misses, 1 eviction
A B A C A   FIFO  1 hit,  4 misses, 2 evictions
```

At capacity zero the policies tie exactly. Under the declared invalidation
fixture both policies count invalidation separately from eviction.

No weighted winner, automatic selection, representative-workload, runtime,
instruction, hardware, atomicity, crash, physical, reduced-defect, security,
or novelty claim is authorized.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
