# Measurement contract: EXP-001

The workload is generated one row at a time, inside the construction interval.
No preloaded input vector is excluded. The sparse capacity calculation is inside
that interval. Both stores own all their payloads and retain exact field values.
Generator seed arithmetic wraps intentionally; stored statistics are never narrowed
relative to the baseline. Goalies use u32 fields and reports u64 fields in both.

Each sample runs in a fresh child process of the same executable. Rounds alternate
inline/sparse and sparse/inline; 2-20 repetitions are supported. Only single-threaded
kernels are measured. Process startup, argument parsing, JSON/reporting, and git/rustc
probes are outside the allocation scope. A warmed monotonic timer measures construction,
then a full decode/digest query. Query includes reconstructing logical rows; it is
one representative traversal, not an application query suite.

The System wrapper records successful allocation/reallocation calls, cumulative
requested bytes, retained requested bytes at construction end, and peak live requested
bytes during construction. Failed allocations are not counted. Realloc replaces old
requested size with new requested size after success: allocator metadata, fragmentation,
and internal temporary old/new copies are not visible. It is not an OS high-water mark.
Counters include any unexpected allocation inside the interval. Instrumentation itself
uses allocation-free atomics and adds overhead to timings. The wrapper is binary-only;
the reusable models forbid unsafe code. Tests must not measure counters concurrently.

Baseline Vec stores complete LogicalRow records. Candidate Vec stores id, points,
and two optional nonzero u32 slots; payload Vecs contain present values. Empty payload
Vecs allocate nothing. Capacity is computed from the deterministic occupancy pattern.
There is no preexisting baseline resident during candidate construction. A real migration
must separately measure coexistence, conversion, API adapters, and serialization.

Report validation rejects malformed fields, unsupported identity/scope, invalid sample
order/count, impossible basic byte bounds, and digest/parity mismatches. It rebuilds the
workload and compares all fields. It does not prove the recorded counters/timings came
from the claimed executable. Source revision identifies the git checkout, not a signed
binary. Dirty runs are explicitly marked and are exploratory evidence. No savings
threshold is enforced: a regression is a valid result.

Retain all samples. The printed summary uses the upper median for even counts. Inspect
construction/query timing and allocation counts in JSON before drawing a conclusion.
Native reports do not measure WASM or Chrome; Android acceptance remains separate.
