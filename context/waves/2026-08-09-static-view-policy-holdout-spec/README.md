# Static View-Policy Holdout Specification Wave

Goal: freeze the first train/test-separated selector without hiding weights,
leakage, ties, or distribution-shift failure.

| Stage | Status | Decision | Next |
|---|---|---|---|
| Policy class | review-complete | one fixed key for all traces | WP-SQ-044 |
| Split | review-complete | corpus, trace, and source strings disjoint | fail closed |
| Loss | review-complete | unique positive checked integer weights | exact empirical sum |
| Ties | review-complete | retain all; first only for deployment control | visible ambiguity |
| Holdout | review-complete | best fixed test policy oracle and regret | shift control |
| Adaptation | held | no features, online, or per-trace policy | later wave |

No statistical-independence, representativeness, sourced-weight, physical,
runtime, feature-selector, security, reduced-defect, or novelty claim is
authorized.

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
