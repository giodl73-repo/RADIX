# Queue-Slot Bakeoff Results

Evidence state: `implemented` symbolic trace and deterministic Rust tests.

## Result

The guarded-axis and exact packed-CAS models tie on the admitted single-slot
lifecycle after optimizing the packed lowering of guarded exchange.

| Case | Packed exact CAS | Guarded exchange lowered to packed CAS |
|---|---:|---:|
| expected lifecycle edge | 1 CAS attempt, 1 state write | 1 CAS attempt, 1 state write |
| mismatch only on target axis | 1 failed CAS | 1 failed CAS |
| mismatch on guard axis | 1 failed CAS | 1 failed CAS |
| complete uncontended push/pop | 4 CAS writes, 1 payload write, 1 payload read | identical |

Both models preserve the same state cycle and the same deterministic 2,000-item
producer/consumer handoff.

## Why the preregistered mixed result failed

The initial guarded lowering used a standalone load followed by a weak CAS
loop. That correct but suboptimal implementation could avoid CAS on a guard
mismatch and perform a successful no-op RMW when only the target differed.

For fixed desired target value, a stronger lowering is available:

1. CAS the sole guard-matching state whose target still needs change.
2. On success, the exchange occurred.
3. On failure observing the desired state, the guarded exchange is already
   satisfied at that observation.
4. On failure observing the opposite guard, reject.

That is one ordinary CAS in every lifecycle case and is exactly the strict
predecessor-to-successor transition used by the packed model. The preregistered
software distinction is therefore falsified rather than promoted.

Guarded flip remains different because its desired target depends on the
observed target; the current packed baseline uses a standalone load plus a CAS
loop for that operation.

## Interpretation

`XCHG.X.IF.Y` remains a useful semantic primitive. This workload supplies no
logical-work advantage over packed word CAS. A future Squarebit result must
come from a lower-cost physical guard/sense/write path, reduced movement, a
different workload, or an operation such as guarded flip whose output genuinely
depends on the observed target.

## Limitations

- This is a single slot, not a bounded multi-slot queue.
- The threaded test is SPSC and not an MPMC proof.
- A producer stopping in `WRITING` or consumer stopping in `READING` strands
  the slot; crash recovery is not provided.
- Both current implementations run on ordinary Rust atomics.
- Symbolic counts are not time, energy, area, or device measurements.
