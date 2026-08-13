# Guarded-Flip Atomicity Bakeoff

Status: **specified** (`WP-SQ-075`)

## Purpose

Test the highest-priority unresolved atomic bright spot:
`FLIP.X.IF.Y(expected_y)` and its symmetric form.

Unlike guarded exchange, the desired target bit depends on the coherently
observed prior state. An ordinary packed implementation therefore needs a
read-modify-write operation or CAS loop rather than one fixed expected/desired
pair.

This is a bounded logical and conventional-CPU experiment. It does not
establish a native Squarebit instruction, coherence protocol, circuit, device,
area, energy, or latency advantage.

## Falsifiable thesis

A guarded flip may expose useful atomic semantics because it combines:

```text
test guard axis + observe target axis + invert target axis
```

at one linearization point.

The Squarebit-specific thesis fails if an ordinary packed atomic word matches
the complete behavior and declared work under both stable-guard and
guard-changing interference. A hypothetical one-step primitive may be retained
only as an explicitly ideal lower bound.

## Frozen operation

For state `(x, y)`, `FLIP.X.IF.Y(expected_y)` is:

```text
if y == expected_y:
    previous = (x, y)
    current = (not x, y)
    return exchanged(previous, current)
else:
    return guard_mismatch((x, y))
```

The guard test, target observation, and target inversion are one linearizable
operation. `FLIP.Y.IF.X` is symmetric.

Every successful flip writes a different full state. A guard mismatch performs
no state write. Failure returns one coherent observed full state.

## Models

| ID | Model |
|---|---|
| `PACKED-CAS` | Ordinary `AtomicU8` containing both bits; load plus weak CAS loop with mask/test/replace. Primary owner. |
| `ATOMIC-SQUAREBIT` | Existing `AtomicSquarebit::flip_x_if_y` or symmetric wrapper. It is an ordinary packed CAS implementation and must alias `PACKED-CAS`. |
| `FETCH-XOR-STABLE` | Ordinary atomic `fetch_xor` control admitted only when the guard is immutable and already known to match. It is invalid for general guard-changing histories. |
| `LOCKED-PAIR` | Mutex-protected `(bool, bool)` control for blocking semantic equivalence and completion accounting. |
| `IDEAL-GUARDED-FLIP` | One conditional full-state RMW with no software-visible retry. Hypothetical lower bound only; never a measured CPU or device result. |

Two separate Boolean atomics are retained only as a negative control. They do
not provide the required composite linearization point when the guard can
change.

## Sequential fixtures

Exhaustively evaluate:

- all four initial states;
- both expected guard values;
- both target axes;
- every model for which the history is valid;
- success and guard-mismatch return values;
- final state, write count, and preserved guard axis.

`PACKED-CAS` and `ATOMIC-SQUAREBIT` must match exactly. Any divergence is an
implementation defect.

## Deterministic concurrent histories

V1 retains these bounded schedules:

1. **Stable matching guard:** `Y=1`; `1`, `2`, `4`, and `8` workers each issue
   `1`, `17`, and `1,001` guarded X flips. Final X equals initial X XOR total
   parity.
2. **Stable mismatching guard:** `Y=0`; the same workers attempt flips guarded
   by `Y=1`. No state write is permitted.
3. **Guard closes:** a guard writer changes `Y:1->0` while flippers contend.
   Every accepted flip linearizes before the close; every later observation
   rejects.
4. **Guard reopens:** `Y:1->0->1` with recorded barriers. Results are checked
   per epoch; no flip may cross a mismatching epoch.
5. **Full-state interference:** strong full-state CAS alternates with guarded
   flips while preserving a generated linearizable history.
6. **Symmetry:** repeat the bounded schedules with X as guard and Y as target.

Schedules use deterministic barriers and seeds. Wall-clock race timing is not
used to define expected outcomes.

## Linearizability and correctness

Each retained history records invocation, response, coherent observation,
successful previous/current state, and operation ordinal. A bounded checker
must find a sequential order that:

- respects per-thread order and non-overlapping real-time order;
- applies the frozen guarded-flip state machine exactly;
- reproduces every returned observation and final state.

The implementation must also retain:

- acquire/release publication with an unrelated payload;
- no torn full-state observations;
- invalid memory-order rejection;
- parity and per-thread completion checks;
- a negative two-atomic history that demonstrates the missing composite
  guarantee;
- explicit one-bit-generation ABA reproduction without claiming a solution.

## Metrics

Report separately:

- standalone atomic loads;
- coherent observations;
- CAS or RMW attempts;
- CAS failures and retries;
- successful state writes;
- guard mismatches;
- masks, target inversions, and conditional branches;
- lock acquisitions for `LOCKED-PAIR`;
- per-thread completed operations and retry distribution;
- final state and history digest.

No weighted score is emitted. Wall-clock latency may be descriptive only after
all models produce valid histories. Energy, area, transfers below the language
atomic, and coherence-internal retries remain unsupported without sourced
models.

## Decision rule

Classify the bounded result as:

- **packed null:** `PACKED-CAS` and `ATOMIC-SQUAREBIT` alias exactly, and no
  measured conventional resource separates them;
- **semantic-only:** the guarded operation prevents an invalid split-atomic
  history but ordinary packed CAS supplies the same guarantee;
- **ideal architectural hypothesis:** `IDEAL-GUARDED-FLIP` removes declared
  software work relative to packed CAS, while no implementation evidence
  exists;
- **held:** histories fail linearizability, aliases diverge, metrics omit
  retries, or deterministic schedules do not reproduce.

No physical or CPU promotion is available in WP-SQ-076.

## Boundaries

Unsupported:

- stronger consensus power or progress guarantees;
- wait-freedom, fairness, or starvation freedom;
- multi-cell or multiword atomicity;
- ABA prevention from one extra bit;
- free memory ordering for unrelated payloads;
- native instruction, cache-coherence, circuit, device, energy, or area
  advantage.

## Exit gate for WP-SQ-076

- exhaustive sequential tables pass;
- packed and `AtomicSquarebit` aliases match exactly;
- deterministic histories pass bounded linearizability checks;
- stable and guard-changing controls are retained;
- invalid fetch-XOR and split-atomic generalizations are rejected;
- symbolic ideal results remain labeled hypothetical;
- no unresolved critical or major role finding;
- repository validation passes.
