# GF(4) Four-of-Two Erasure Specification

Status: frozen for WP-SQ-020 specification review

## Purpose

Demonstrate a complete, exhaustively verifiable workload in which Squarebits
are field symbols rather than an ordered radix: encode two `GF(4)` message
symbols into four code symbols and recover the message from any two correct
survivors.

This is an established linear-code construction over a finite field. The wave
tests architectural and semantic fit; it does not claim a new code, improved
rate bound, physical reliability, or performance advantage.

## Generator

The fixed `4 x 2` generator matrix is

```text
G = [ 1  0     ]
    [ 0  1     ]
    [ 1  1     ]
    [ 1  alpha ]
```

For message `(m0,m1)`, the codeword is

```text
c0 = m0
c1 = m1
c2 = m0 + m1
c3 = m0 + alpha*m1
```

Every pair of generator rows MUST have rank two. Therefore any two code symbols
are sufficient to recover both message symbols. The code stores four symbols,
or eight information bits of physical capacity, to protect a four-bit message.
It does not increase information content.

## Erasure recovery

Input is `[Option<Gf4>;4]`; `None` means a known erasure. Recovery:

1. Count survivors and fail when fewer than two remain.
2. Select the first two survivor indices in ascending order.
3. Form a `2 x 3` augmented matrix whose rows are
   `[G[i,0], G[i,1], received[i]]`.
4. Compute canonical RREF through the selected typed-field, packed-LUT, or X/Y
   coefficient backend.
5. Require rank two and read `(m0,m1)` from the augmented column.
6. Re-encode the recovered message.
7. Compare every supplied survivor with the reconstructed codeword and fail on
   the first inconsistency.

Extra survivors are validation equations, not silently discarded. Recovery is
deterministic because survivor selection, pivoting, and inconsistency order are
all ascending.

## Failure semantics

- `INSUFFICIENT_SURVIVORS(found=0|1,required=2)` is an erasure failure.
- `INCONSISTENT_SURVIVOR(index,observed,expected)` means supplied non-erased
  symbols do not belong to the reconstructed codeword.
- A rank failure after selecting two generator rows is an internal invariant
  failure and MUST be represented explicitly rather than guessed around.

This code guarantees recovery from at most two known erasures. It does not
promise correction of unknown symbol errors. Consistency checking can detect
many corrupt survivor sets, but detection is not correction.

## Backends and traces

All three elimination backends MUST return the same message, reconstructed
codeword, selected survivor pair, RREF, rank, and pivot columns. The elimination
trace remains backend-specific. Encoding and consistency verification use the
typed field oracle in this first correctness wave and are outside any backend
performance comparison.

A later bakeoff must lower encoding, reconstruction, survivor checking, input
layout, erasure bitmap handling, and output materialization through every model
before making a performance claim.

## Exhaustive suite

For each of all 16 messages:

- encode and verify the four defining equations;
- recover under every one of the 16 erasure masks with at least two survivors;
- compare all three backends;
- explicitly cover all six exactly-two-survivor pairs;
- fail all masks with zero or one survivor;
- with all four symbols present, replace each position by each of the other
  three values and require inconsistency detection.

## “Easier logic” evidence

Admissible results include a single matrix equation for encoding, one generic
elimination engine for recovery, exhaustive finite-domain verification, and
the absence of noninvertible nonzero pivots. These support semantic simplicity
and verification claims. They do not establish fewer human bugs, lower device
fault rate, or cheaper hardware.

## Admission gate

No code is admitted until review confirms generator rank, capacity/rate,
deterministic survivor selection, augmented-matrix orientation, consistency
checking, failure types, complete test domain, and prior-art boundaries.
