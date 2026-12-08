# Feature-Conditioned View-Policy Holdout Specification

Status: frozen by WP-SQ-045 and implemented by WP-SQ-046.

## Question

Can a predeclared operation-mix feature repair the static policy's row/plane
distribution-shift failure without inspecting candidate outcomes at inference?

## Feature and classes

For each complete trace program, count row-oriented operations (`ReadRow`,
`ReplaceRow`) and plane-oriented operations (`ReadPlane`, `ReplacePlane`). The
feature is available before policy replay and yields exactly one class:

- `RowDominant` when row count is greater;
- `Balanced` when counts are equal;
- `PlaneDominant` when plane count is greater.

Operation type only is used. State values, addresses, masks, observations,
candidate costs, test labels, and source metadata do not affect the class.

## Training and fallback

The static holdout loss and direct corpus/trace/source disjointness rules remain
unchanged. Training records are partitioned by class. Each observed class
selects all minimizing fixed policy keys from its training subset and deploys
the first as a deterministic tie-break.

An unobserved class MUST use the globally selected static training key and be
marked `GlobalStaticFallback`; it is never inferred from a neighboring class.
The global static holdout result remains embedded as the baseline.

## Holdout evaluation and oracles

Each test trace is classified before replay and evaluated with its class key or
explicit fallback key. Report every trace's class, key, selected loss, and best
per-trace candidate loss.

Aggregate comparators are:

- static baseline test loss: the globally trained static key;
- class oracle: sum of each test class's best one fixed key over that class;
- per-trace oracle: sum of each trace's best candidate loss.

Feature regret is reported against both oracles. The class oracle may use test
outcomes and is evaluation-only. The per-trace oracle is stronger and likewise
cannot be deployed. All sums/subtractions use checked `u128`.

## Verification obligations

- feature counts and class boundaries are exact for reads and writes;
- classification is invariant to state values, addresses within orientation,
  source metadata, and candidate order;
- static loss/split validation occurs before feature training;
- observed class models retain all ties and exact training trace counts;
- unobserved test classes use and report global static fallback;
- mixed row/plane training with both classes can remove the static selector's
  opposing-orientation miss regret on a shifted mixture;
- training without a test class cannot repair that shift and reproduces the
  static failure through fallback;
- selected loss is never below the class or per-trace oracle;
- per-trace oracle loss is never above class-oracle loss;
- reordering records within either corpus does not change models, aggregate
  losses, or regrets;
- the complete static baseline and every per-trace decision remain in output.

## Claim boundary

Established: categorical feature partitioning, fallback policies, holdout
oracles, and regret comparisons are conventional methods.

Implemented: pre-outcome access-class extraction, per-class empirical-risk
policies, explicit fallback, and holdout comparisons.

Simulated only on declared synthetic corpora: repair of row/plane mixture shift
and failure on unseen classes under cache-miss loss.

Unsupported: optimal features, statistical independence, representativeness,
future prediction outside tested classes, continuous/online adaptation,
per-operation switching, switching overhead, sourced weights, runtime,
hardware or physical advantage, security, reduced defects, or novelty.
