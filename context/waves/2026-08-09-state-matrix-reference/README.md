# Multidimensional State Matrix Reference Wave

Goal: implement the reviewed state-matrix semantics as a deterministic Rust
reference without displacing the numeric, field, spatial, or tagged tracks.

| Stage | Status | Decision | Next |
|---|---|---|---|
| Row state | implemented | `StateMatrix<I,D>` stores one `DimBit<D>` per item | workload fixtures |
| Constraints | implemented | inspectable values replace arbitrary callbacks | richer constraint algebra later |
| Transitions | implemented | validated guards/effects and non-mutating failures | transition tables later |
| Views | implemented | row, scalar table, and dimension planes round-trip | independent lowerings |
| Scheduling | implemented | snapshot and explicit in-place propagation differ observably | concurrency later |
| Relations | implemented | dense directed existential image with full edge accounting | sparse/bitset controls |
| Physical claims | held | this is deterministic software semantics | device model required |

No independent-lowering performance, hardware atomicity, physical advantage,
reduced-defect, capacity, or novelty claim is authorized by this wave.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
