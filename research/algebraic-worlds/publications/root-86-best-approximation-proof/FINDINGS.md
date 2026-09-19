# ROOT-86 Findings

Status: private, internally proof-complete

| ID | Finding | Evidence |
|---|---|---|
| F-01 | The exact denominator threshold is `0<q<q_(n+1)` for second-kind error. | Draft sections 2-5; Ikenaga approximation theorem. |
| F-02 | Strict uniqueness follows from a complete integer-basis sign split, not from the three root examples. | Draft section 5; argument and derivation traces. |
| F-03 | `n>=1` avoids the possible initial `q_0=q_1=1` case. | Draft section 2; denominator recurrence. |
| F-04 | Unreduced candidate pairs are included automatically by the unimodular basis. | Draft sections 3 and 5. |
| F-05 | First-kind and second-kind objectives cannot be conflated. | Exact `sqrt(6)` counterexample, draft section 7. |
| F-06 | The three ROOT-85 examples pass a high-precision enumeration diagnostic. | `scripts/check-best-approximation-cases.py` checks nearby integer candidates for every `q<q_(n+1)`; all farther numerators have error above one. |
| F-07 | No P1/P2/P3 fault remains in the simulated argument or derivation checks. | `signals/simulate/argument/` and `signals/simulate/derivation/` ROOT-86 artifacts. |

No public-release claim is made. Final external review, citation format,
rights/licensing review, and portfolio visibility approval remain open.
