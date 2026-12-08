# LLM Globally Optimal Additive Codebook Specification

Status: **implemented** (`WP-SQ-055`, `WP-SQ-056`)

## Purpose

Find the global minimum groupwise squared reconstruction error over every
ordered four-level additive Squarebit codebook, then compare it with the
unrestricted four-level optimum and the earlier projected-codebook control on
the identical frozen SmolLM2 sample.

This wave measures weight reconstruction only. It does not measure perplexity,
task quality, runtime, memory traffic, hardware efficiency, or device physics.

## Frozen experiment

Reuse without alteration the model, digest, 12 tensors, row-local group sizes
32 and 64, and 6,144 value-independent groups frozen by
`LLM-TENSOR-FIT.md`. No group may be added, removed, or selected by outcome.

## Additive codebook

Every ordered additive four-level codebook has the form

```text
c0 = m - a, c1 = m - b, c2 = m + b, c3 = m + a
a >= b >= 0.
```

This is equivalent to ordered levels satisfying `c0 + c3 = c1 + c2`.
Coincident levels are permitted on the cone faces and remain part of the
four-symbol representation even though fewer distinct reconstruction values
are then used.

## Global optimization

Sort each group and enumerate every weakly ordered three-boundary partition
`0 <= i <= j <= k <= n` into four contiguous clusters. Empty assigned clusters
are allowed because coupled additive levels can be optimal while unused. For
each fixed partition, minimize SSE over the
convex cone `a >= b >= 0` by evaluating every possible active set:

1. unconstrained interior, accepted only when `a > b > 0`;
2. `b = 0`, accepted only when `a > 0`;
3. `a = b = t`, accepted only when `t > 0`;
4. `a = b = 0`.

Normal equations use cluster counts, sums, and total squared sum. Linear
systems use deterministic partial pivoting and reject singular or nonfinite
solutions. Derived SSE may clamp only a roundoff-scale negative value; other
negative or nonfinite results fail explicitly.

Choose the minimum feasible candidate by SSE, then boundary triple, then the
active-set order above. Reassign every input to its nearest final level and
require its SSE to agree with the fixed-partition optimum within declared
floating-point tolerance. A material improvement is an invariant failure,
because it would expose an omitted partition or solver defect.

The enumeration is global: nearest assignments to ordered scalar levels are
contiguous but may be empty; the weak-boundary enumeration contains that
partition; and the active-set solve is the convex optimum for that partition.

## Reported comparison

Retain all earlier unrestricted and projected figures and add:

- globally optimal additive SSE;
- additive penalty over unrestricted SSE, divided by original group energy;
- recovery relative to the projected-and-reassigned additive penalty;
- active-set face counts;
- paired summaries by group size, layer, projection, tensor, and aggregate.

Aggregate ratios use raw summed SSE and energy, never means of group ratios.

## Required controls

- exactly additive four-level data recover zero SSE;
- the result never exceeds the earlier projected-and-reassigned SSE beyond
  tolerance and never beats the unrestricted optimum beyond tolerance;
- fixtures exercise the interior, `b=0`, `a=b`, and vertex faces;
- a small independent exhaustive grid brackets the analytic result;
- offset and positive-scale equivariance;
- repeated values and ties are deterministic;
- nearest reassignment agrees with the selected fixed partition;
- fewer than four values, nonfinite values, singular arithmetic, and violated
  invariants fail explicitly.

## Interpretation boundary

A smaller penalty than projection demonstrates only that joint constrained
fitting was a materially stronger mathematical control. A small remaining
penalty supports testing whole-model quality; it does not predict perplexity
or establish a computing advantage. A large penalty falsifies this additive
scalar-codebook hypothesis for the frozen sample, not multidimensional state
or other Squarebit interpretations.

## Exit gate for WP-SQ-056

- solver, adapter, and tests are Rust;
- the proof obligation and every cone face are tested;
- all 6,144 paired groups are retained;
- no unresolved critical or major role finding;
- all repository validation gates pass.
