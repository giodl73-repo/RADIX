# ROOT-93 findings

Status: private, internally proof-complete

| ID | Finding | Evidence |
|---|---|---|
| F-01 | Every nonzero-norm solution has exactly one positive reduced representative in `[|M|,|M|phi²)`. | Draft reduction and uniqueness proof; ROOT-92 unit group. |
| F-02 | Every representative has `|b|<2|M|` and is found by a finite perfect-square/parity/interval test. | Draft bound and equation (3); exact checker. |
| F-03 | The seed set is empty iff the norm equation is empty, and its size is the exact orbit count. | F-01–02, without class-number assumptions. |
| F-04 | `M=2` is empty while `M=11` has two orbits; one-orbit and universal-existence assumptions both fail. | Draft modular argument and finite enumeration; checker. |
| F-05 | `M=0` is the singleton fixed orbit; phi swaps `M` and `-M` for nonzero M. | Draft boundary section; ROOT-89. |

No claim about arbitrary quadratic fields, visible-order orbit counts,
or external publication readiness is made.
