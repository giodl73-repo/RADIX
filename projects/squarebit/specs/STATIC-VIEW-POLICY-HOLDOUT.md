# Static View-Policy Holdout Specification

Status: frozen by WP-SQ-043 and implemented by WP-SQ-044.

## Question

Does one fixed `(orientation, replacement, capacity)` policy selected on a
training trace corpus retain its explicitly weighted model-event loss on a
provenance-disjoint test corpus?

This is the first automatic-selection control. It is intentionally a static
policy with no workload features, per-trace adaptation, online feedback, or
hardware weights.

## Split custody

Training and test corpora MUST have different corpus IDs. No trace ID or source
locator may occur in both corpora. These exact string checks prevent direct
identity leakage; they do not prove statistical independence, distinct causal
origin, or absence of near duplicates.

Both corpora retain their own trace and operation denominators. Loss is summed
over all events, so longer traces contribute more. No per-trace or per-operation
normalization is implicit.

## Loss

A loss specification is a nonempty ordered list of unique terms
`(ViewCostMetric, positive u128 weight)`. Every admitted metric is minimized.
`CacheHits` is rejected because it is a reward-like counter that requires an
explicit transformation before entering minimized loss. All products and sums
use checked `u128`; overflow fails the complete evaluation.

Weights are declared model assumptions. They are not time, energy, area,
instructions, or physical measurements unless a later artifact supplies units
and source custody.

## Selection and evaluation

Every candidate is replayed through the existing eager-controlled corpus
analysis on training and test corpora with the same ordered metrics.

1. Compute each candidate's weighted training loss.
2. Retain every training minimizer; select the first only as a deterministic
   deployment tie-break in existing candidate order.
3. Evaluate that selected key unchanged on the test corpus.
4. Compute every fixed candidate's test loss and retain every test minimizer.
5. Report holdout regret:

```text
selected test loss - minimum fixed-policy test loss
```

The test oracle is the best one fixed policy for the entire test corpus, not a
per-trace oracle. Zero regret means the selected fixed policy tied the holdout
fixed-policy minimum under this exact split and loss. It does not prove future
generalization or physical advantage.

## Verification obligations

- empty, duplicate, zero-weight, or reward-like loss terms fail before replay;
- same corpus IDs and overlapping trace IDs/source locators fail before replay;
- candidate keys and objective totals align exactly across train/test analyses;
- weighted multiplication/addition and regret arithmetic are checked;
- all minimizer ties are retained and deterministic deployment selection is
  the first training minimizer only;
- identical-distribution synthetic controls can produce zero holdout regret;
- a declared row/plane distribution shift produces positive regret for the
  static selector and remains a negative result;
- swapping train/test corpora can change the selected policy and regret;
- loss-term order does not change scalar losses when metric/weight pairs are
  unchanged, though the declared order remains recorded;
- evaluation emits every candidate's training and test loss plus both corpus
  denominators.

## Claim boundary

Established: holdout evaluation, weighted empirical risk, deterministic tie
breaking, leakage checks, and regret are conventional methods.

Implemented: exact static-policy training, disjoint holdout replay, checked
weighted loss, complete ties, and fixed-oracle regret.

Simulated only when run on declared synthetic corpora: matched and shifted
generalization behavior under the abstract event model.

Unsupported: sourced weights, corpus independence or representativeness,
future prediction, feature-based or online adaptation, per-trace selection,
cross-validation, statistical uncertainty, wall-clock speed, generated
instructions, hardware or physical advantage, security, reduced defects, or
novelty.
