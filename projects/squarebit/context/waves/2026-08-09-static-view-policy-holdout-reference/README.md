# Static View-Policy Holdout Reference Wave

Goal: establish the generalization floor for policy selection with explicit
loss, direct leakage rejection, complete ties, and fixed-policy test regret.

| Stage | Status | Result | Next |
|---|---|---|---|
| Loss | implemented | unique positive checked event weights | sourced weights later |
| Split | implemented | corpus/trace/source strings disjoint | statistical grouping later |
| Selection | implemented | all minima retained; first deterministic key deployed | ambiguity visible |
| Matched control | simulated | plane-to-plane miss loss has zero regret | expected control |
| Shift control | simulated | plane-to-row and row-to-plane each incur 9 miss regret | negative retained |
| Adaptation | held | fixed policy cannot respond to distribution shift | feature baseline later |

The matched result does not establish generalization. The shifted result shows
the static selector choosing the orientation learned from training and failing
on the opposite access distribution. This is the intended baseline failure,
not an implementation defect.

No sourced physical weights, statistical independence, corpus
representativeness, future prediction, feature/online adaptation, runtime,
hardware, physical, security, reduced-defect, or novelty claim is authorized.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
