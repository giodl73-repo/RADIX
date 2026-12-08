# ROOT-95 findings

Status: private, internally proof-complete

| ID | Finding | Evidence |
|---|---|---|
| F-01 | The full ring is `Z[sqrt(3)]`, so there is no full/visible index-two split. | ROOT-88 and draft §1. |
| F-02 | Norm-minus-one units do not exist, by the mod-3 square obstruction. | Draft §1; Conrad Example 6.1. |
| F-03 | Every unit is uniquely `±(2+sqrt(3))^n`. | Draft interval proof; exact bounded checker; Conrad Example 5.5 corroboration. |
| F-04 | Every nonzero fixed-norm orbit has exactly one seed in `[|M|,|M|(2+sqrt(3)))`. | Draft reduction and uniqueness. |
| F-05 | The exact bound `|b|<2|M|` gives a finite square-test solvability and orbit-count algorithm. | Draft equation (4); checker. |
| F-06 | Norm -1 and 2 are empty; norm 13 has two orbits; zero is one fixed orbit. | Draft examples and exact checker. |

No claim about arbitrary real quadratic fields or external release.
