# SquareGrid Geometry Reference Wave

Goal: implement the smallest Rust reference for admitted rectangular topology
and the 2-by-2 eight-bit `SquareByte`.

| Stage | Status | Decision | Next |
|---|---|---|---|
| Topology dependency | complete | WP-SQ-012 fixed point reached | preserve boundaries |
| Grid and planes | complete | nested row/column arrays with local X/Y | future neighborhoods |
| Geometry | complete | rectangular transpose/rotation and distinct local rotation | future spatial traces |
| Serialization | complete | row/column paths explicit | future Morton path |
| Neighborhood/carry | held | boundary and arithmetic packages required | future waves |

No physical-layout, routing, neighborhood-performance, arithmetic, aggregate
atomicity, or density claim is authorized by this wave.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
