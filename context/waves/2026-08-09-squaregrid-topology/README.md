# SquareGrid Topology Specification Wave

Goal: stop treating aggregate dimensional bits as necessarily linear and
freeze a rectangular topology contract before grid implementation.

| Stage | Status | Decision | Next |
|---|---|---|---|
| Concept split | complete | state, layout, and algebra are independent | preserve distinctions |
| SquareByte | review-complete | 2-by-2 Squarebits equal eight bits | preserve capacity |
| SquareGrid topology | review-complete | two Boolean planes over row/column cells | implementation wave |
| Carry modes | review-complete | no default 2D integer or carry path | typed implementations only |
| Spatial benchmarks | review-complete | topology-first suite precedes promotion | preregister fixtures |
| Rust grid code | held | separate implementation package required | future work package |

No physical-layout, native-routing, arithmetic, atomic-grid, density, or
performance claim is authorized by this wave.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
