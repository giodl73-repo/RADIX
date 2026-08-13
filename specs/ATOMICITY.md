# Squarebit Atomicity Specification

Status: frozen for WP-SQ-006A specification review

## Scope

This specification defines the logical contract for atomic operations on one
Squarebit state `(x, y)`. It does not assert that a physical device implements
the contract cheaply or at all.

Atomicity applies to one cell only. An array or `Squareword<N>` is not one
atomic object unless a separate wider contract explicitly makes it so.

Every successful or failed operation MUST be linearizable: it appears to take
effect at one instant between invocation and response. No observer may see a
torn intermediate state.

## Full-cell operations

### `LOAD.XY(order)`

Returns one coherent `(x, y)` state.

### `STORE.XY(desired, order)`

Replaces the full state atomically.

### `CAS.XY(expected, desired, success_order, failure_order)`

If the observed full state equals `expected`, replace it with `desired` and
report success. Otherwise leave the state unchanged and return the observed
full state. Strong and weak/spurious-failure variants MUST be distinct if both
are implemented.

## Guarded axis exchange

The operation suggested as “swap X if Y is equal” is named
`XCHG.X.IF.Y` to avoid confusion with geometric `SWAP`, which exchanges axes.

### `XCHG.X.IF.Y(expected_y, desired_x, success_order, failure_order)`

At one linearization point:

```text
if y == expected_y:
    old = (x, y)
    state = (desired_x, y)
    return success(old)
else:
    return failure((x, y))
```

The comparison of `y` and replacement of `x` are one indivisible operation.
Concurrent changes are ordered by their linearization points. A successful
write of the value already present is still a successful atomic operation.

`XCHG.Y.IF.X` is the symmetric operation.

### Guarded flip

`FLIP.X.IF.Y(expected_y)` is the special case that replaces `x` with
`x xor 1` when the guard matches. `FLIP.Y.IF.X` is symmetric. A controlled
flip such as `(x, y) -> (x, y xor x)` is a total-state transformation and MUST
also be linearizable when exposed atomically.

## Memory ordering

Rust implementations MUST expose or deliberately restrict standard atomic
ordering classes: relaxed, acquire, release, acquire-release, and sequentially
consistent. Invalid success/failure ordering combinations MUST be rejected.

Atomic state transition and memory ordering are separate guarantees. Having
four coherent states does not itself order unrelated memory.

## Required baselines

Every atomic experiment MUST compare against:

1. an ordinary atomic word holding both bits and using word-wide CAS;
2. a CAS loop implementing the guarded-axis operation with mask/test/replace;
3. two separate binary atomics, explicitly labeled as not providing composite
   atomicity unless augmented;
4. a lock-protected pair when blocking synchronization is relevant;
5. a measured or parameterized Squarebit primitive only when such a model
   exists.

The ordinary atomic word is the primary logical baseline. Squarebit does not
gain computational universality, asymptotic complexity, or a stronger
concurrency guarantee merely from containing four states.

## Required metrics

- atomic attempts, successes, failures, spurious failures, and retries;
- loads, stores, read-modify-write operations, masks, branches, and fences;
- logical and physical cells addressed;
- contention level and per-thread completion distribution;
- critical-path depth and temporary state;
- torn-read, lost-update, and invalid-state observations;
- latency and energy only under a sourced implementation model.

## Correctness tests

The implementation wave MUST include:

- exhaustive sequential transition tables for all four states;
- generated concurrent histories checked for linearizability;
- interference between full CAS and each guarded-axis operation;
- acquire/release message-passing tests;
- contention and retry tests with deterministic seeds;
- tests that failure returns a coherent observed state;
- tests that no combination of axis operations exposes a torn state.

## ABA and bounded state

Four states provide little version space. If one axis is treated as a version
or generation tag, it wraps after two values and can reproduce an earlier full
state quickly. Experiments MUST expose ABA histories and MUST NOT claim that a
single extra axis solves ABA generally.

## Discriminating hypothesis

Guarded axis exchange is logically emulable with ordinary word CAS. It becomes
a Squarebit advantage only if a matched implementation reduces a declared
resource—such as read-modify-write retries, transfers, addressed area, energy,
or transition depth—while preserving linearizability, memory order, and fault
behavior.

The broader candidate taxonomy is maintained in
`docs/SEMI-ATOMIC-OPERATIONS.md`.
