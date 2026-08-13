# Semi-Atomic Operation Catalog

## Meaning of “semi-atomic”

This project uses **semi-atomic** as an informal research label for an action
that programmers intend as one indivisible state transition but commonly
express as multiple reads, tests, writes, fields, locations, or ordering steps.
It is not a new formal concurrency class.

The relevant question is not whether Squarebit can express the state. It is
whether a declared Squarebit primitive can implement the complete transition
more cheaply than an ordinary atomic word, CAS loop, lock, sequence counter,
descriptor algorithm, or transaction.

## Classification

| Class | Meaning |
|---|---|
| `LOCAL` | guard and update fit in one Squarebit |
| `PACKED` | already fits naturally in an ordinary atomic word |
| `WIDE` | spans multiple cells or words and needs wider atomicity |
| `ORDERED` | atomic state alone is insufficient; memory ordering is central |
| `TRANSACTIONAL` | arbitrary invariants, rollback, or multiple locations dominate |

One pattern may belong to several classes.

## 1. Check-then-act

| Intended action | Race in a split implementation | Squarebit candidate | Strong baseline |
|---|---|---|---|
| set X only if Y equals a guard | Y changes between test and X write | `XCHG.X.IF.Y` | packed word CAS loop |
| flip X only if Y equals a guard | same | `FLIP.X.IF.Y` | fetch-update/CAS loop |
| reserve if available | two claimants observe available | guarded state transition | CAS or test-and-set |
| initialize if absent | duplicate initialization | four-state lifecycle CAS | once primitive or word CAS |
| decrement if nonzero | underflow after stale test | guarded decrement only if counter fits | fetch-update/CAS loop |
| update if version matches | stale write after validation | guarded exchange if value and version fit | versioned word CAS |

The first four are `LOCAL` candidates. They are also `PACKED`: ordinary word
CAS already provides the logical guarantee when the fields fit one word.

## 2. Read-modify-write on shared fields

- test-and-set, test-and-clear, and test-and-toggle;
- fetch-and-add/subtract, increment, and decrement;
- fetch-and-AND/OR/XOR;
- atomic minimum, maximum, clamp, and saturating update;
- masked bitfield replacement;
- exchange one field while preserving neighboring fields.

These operations have long required atomic read-modify-write rather than a
separate load and store. Squarebit may provide compact axis-local forms, but an
ordinary atomic word is the mandatory baseline. False sharing, ownership, and
cache-coherence traffic must be measured rather than inferred.

## 3. Coupled metadata

| Coupled state | Invariant sought | Squarebit fit | Principal hazard |
|---|---|---|---|
| value + valid | data is consumed only when valid | one-bit value only | publication ordering |
| dirty + valid | impossible or controlled flag combinations | direct `B^2` FSM | concurrent flag owners |
| payload + status | status describes the same payload generation | tiny payload only | stale status or overwrite |
| occupancy + generation | slot reuse is distinguishable | one-bit generation | rapid wrap and ABA |
| lock + waiter flag | unlock sees pending waiter | direct state machine | fairness and wakeup ordering |
| reference + liveness | no resurrection after final release | count rarely fits | underflow and reclamation |
| pointer + tag | pointer identity includes a version | does not fit one cell | ABA and word width |
| index + generation | handle rejects recycled slot | does not fit one cell | generation wrap |

Squarebit is best aligned with genuinely two-Boolean state machines. Larger
payloads, pointers, counters, and generations move the problem to a wider word.

## 4. Publication and handoff

Common patterns include data-plus-ready, payload-plus-ownership,
initialized-plus-visible, completion-plus-result, and cancel-plus-complete.
Coherent cell state does not by itself order other memory. Release/acquire or a
stronger declared memory order remains necessary.

`XCHG.X.IF.Y` could combine a local guard and state handoff. It cannot make an
unrelated payload visible without the required ordering semantics. Rust’s
official atomic documentation distinguishes atomic modification from the
ordering of other memory: <https://doc.rust-lang.org/std/sync/atomic/enum.Ordering.html>.

## 5. Snapshot and validation

- read multiple fields from one logical generation;
- copy data only if its version remains unchanged;
- detect an update in progress;
- switch atomically between two data copies;
- obtain a consistent multi-object snapshot.

A Squarebit can hold a tiny state/version pair, but one version bit wraps
quickly and cannot validate a large payload by itself. Sequence counters solve
a broader consistency problem through versioned retry and serialized writers;
Linux documents both the retry protocol and its pointer/preemption limitations:
<https://docs.kernel.org/locking/seqlock.html>.

## 6. Pointer and reclamation patterns

- pointer plus ABA tag;
- free-list head plus generation;
- reference count plus object state;
- pointer publication plus hazard metadata;
- node link plus logical-deletion mark.

These usually exceed one Squarebit. Compact axes may represent deletion or
ownership flags, but reclamation safety concerns object lifetime across other
memory. A one-bit tag is explicitly not an ABA solution.

## 7. Double- and multi-location atomicity

- double compare-and-swap over two locations;
- multiword compare-and-swap;
- atomic move or exchange between addresses;
- update two queue ends or linked-structure fields;
- install an edge and associated metadata together;
- transfer value between independently stored records;
- publish multiple related pointers as one generation.

One Squarebit helps only if the complete invariant can be co-located into its
two axes. Eight individually atomic Squarebits still do not make an atomic
eight-cell word. Multiword CAS research uses descriptors and helping to build
wider atomic updates from ordinary CAS; the Cambridge systems research archive
links the Harris–Fraser–Pratt work and related atomic-snapshot research:
<https://www.cl.cam.ac.uk/research/srg/netos/projects/archive/lock-free/>.

## 8. Transactions and compound invariants

- update arbitrary collections of fields;
- preserve invariants across dynamic sets of locations;
- roll back on conflict or failure;
- compose independently written operations;
- combine atomicity with isolation or durability.

These are `TRANSACTIONAL`. A four-state cell is not a substitute for software
or hardware transactional memory, database transactions, or distributed
consensus.

## 9. Progress and synchronization strength

Atomicity, linearizability, lock-freedom, wait-freedom, fairness, and memory
ordering are separate properties. Compare-and-swap is already a powerful
synchronization primitive; Herlihy’s wait-free hierarchy is required prior art
for any claim about stronger “computing power”:
<https://courses.csail.mit.edu/6.852/05/papers/p124-herlihy.pdf>.

Squarebit may improve **state expressivity per cell operation**. It does not
automatically improve computability, consensus strength, progress guarantees,
or composition across cells.

## Highest-priority experiments

1. `XCHG.X.IF.Y` versus a packed word CAS loop under interference.
2. `FLIP.X.IF.Y` and total-state controlled flip versus masked CAS.
3. Four-state queue-slot lifecycle versus packed sequence/status metadata.
4. dirty/valid and owner/waiter state machines under independent writers.
5. publish/ready message passing across every supported memory order.
6. ABA demonstrations with a one-bit generation axis.
7. two-cell and eight-cell invariants to prove where atomicity stops.

The expected first result is that ordinary word CAS ties the logical behavior.
The discriminating measurements are retries, transfers, addressed cells,
depth, area, energy, and fault behavior under an actual implementation model.
