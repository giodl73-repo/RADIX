# Algorithm Bakeoff Specification Wave

Goal: freeze the benchmark contract for hallmark algorithms before writing
the trace engine or algorithm implementations.

| Stage | Status | Decision | Next |
|---|---|---|---|
| Algorithm roadmap | review-complete | claim ladder and strong baselines required | preserve null hypotheses |
| Plan role review | complete | atomicity promoted; naive binary controls rejected | write normative specs |
| Cost-model specification | review-complete | vector accounting; no unsourced scalar score | preserve model boundaries |
| Hallmark specification | review-complete | search, sort, sets, graphs, and FSMs staged | open implementation wave |
| Atomicity specification | review-complete | guarded axis exchange specified against word CAS | open implementation wave |
| Squareword operators | review-complete | independent lane carry; arithmetic and atomicity separated | preserve typed modes |
| Rust implementation | held | no algorithm code admitted in this wave | open implementation wave after fixed point |

No speed, energy, density, atomicity-cost, or algorithmic-advantage result is
authorized by this wave.

Reviews: [plan](PLAN-ROLE-REVIEW.md) and
[specifications](SPEC-ROLE-REVIEW.md), with a
[semi-atomic and Squareword addendum](SPEC-ROLE-REVIEW-ADDENDUM.md).
