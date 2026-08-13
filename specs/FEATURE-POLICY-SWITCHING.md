# Feature-Policy Switching Overhead Specification

Status: frozen by WP-SQ-047 and implemented by WP-SQ-048.

## Question

After explicit classifier and policy-transition costs are charged, when does
the feature-conditioned selector still improve on its fixed static baseline?

## Ordered deployment

Test traces execute in corpus order. Deployment begins in the globally selected
static training key. Before each trace, its already-recorded feature decision
is applied. A transition compares the complete previous and next keys and
separately counts changes in:

- primary orientation;
- replacement policy;
- capacity in complete slices.

Multiple components may change on one boundary and every changed component is
charged. The current key then becomes the selected trace key. Record order is
intentionally semantically relevant to overhead, unlike unordered aggregate
feature loss.

## Declared overhead coefficients

`FeatureDeploymentCosts` contains four nonnegative `u128` coefficients:

- classification cost per test trace;
- orientation-change cost;
- replacement-change cost;
- capacity-change cost.

Zero is an admitted logical control. Products and sums use checked `u128` and
fail the complete assessment on overflow. These coefficients use the same
abstract loss unit as the feature holdout; they are not physical values without
later source custody.

## Comparison

```text
feature deployment loss =
    feature logical test loss
  + trace count * classification cost
  + orientation changes * orientation cost
  + replacement changes * replacement cost
  + capacity changes * capacity cost
```

Static deployment loss is the embedded static selected test loss. Report every
ordered transition, all component counts and charges, and whether feature
deployment is better, tied, or worse by an exact magnitude.

## Verification obligations

- zero coefficients reproduce logical feature loss;
- same-key decisions produce no transition charge;
- a multi-component change charges every changed component exactly once;
- initial static-to-first-decision change is counted;
- the observed mixed fixture has one orientation change in row/plane/plane
  order and exact break-even at orientation cost `6` when classification is
  zero;
- costs below/equal/above break-even report better/tie/worse;
- reordering the same decisions can change transition count and deployment
  outcome while logical feature loss stays fixed;
- classification cost alone can erase the logical gain;
- unseen-class fallback with equal logical loss becomes worse for every
  positive classification cost;
- multiplication/addition overflow returns no assessment.

## Claim boundary

Established: transition accounting and break-even sensitivity are conventional
architecture controls.

Implemented: ordered component transitions, checked charges, exact comparison,
and retained break-even/fallback controls.

Simulated: better/tie/worse outcomes under declared abstract coefficients.

Unsupported: actual classifier/switch latency, energy, area, cache migration,
state conversion, concurrency, persistence, optimal scheduling, sourced
physical weights, runtime or hardware advantage, security, reduced defects, or
novelty.
