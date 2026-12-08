# Multidimensional State Matrix Specification Wave

Goal: open a dedicated track for collections of items carrying
multidimensional Boolean state alongside the existing numeric, field, spatial,
and tagged-quantity tracks.

| Stage | Status | Decision | Next |
|---|---|---|---|
| Axis model | review-complete | item, dimension, relation, space, and time remain distinct | bounded API |
| Transition semantics | review-complete | guarded row effects with explicit constraints | WP-SQ-028 |
| Scheduling | review-complete | snapshot rounds are normative; in-place order is explicit | divergence fixture |
| Atomicity | review-complete | row, batch, and matrix atomicity are separate contracts | no hardware claim |
| Controls | review-complete | packed rows and bit planes are co-equal mandatory controls | reference bakeoff |
| Prior art | bounded | transition systems and symbolic Boolean state are established | dedicated survey later |

No novelty, capacity, reduced-defect, whole-matrix atomicity, or physical
performance claim is authorized by this wave.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
