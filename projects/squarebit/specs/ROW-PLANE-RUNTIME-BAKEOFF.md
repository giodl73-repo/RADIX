# Row/Plane Runtime Bakeoff Specification

Status: **specified** (`WP-SQ-071`)

## Purpose

Measure the strongest current Squarebit bright-spot candidate: selecting
between item-major rows and dimension-major bitplanes from a trace's known
operation mix.

This is a conventional CPU layout experiment. It does not require or establish
a physical Squarebit device.

## Falsifiable thesis

Packed rows already serve item-local reads and guarded updates. Bitplanes
already serve population-wide Boolean predicates. The proposed capability is a
pre-outcome selector that uses the known operation program to choose an
orientation and pays every required conversion.

The thesis fails if fixed layouts or an eager coherent dual view dominate the
selector after conversion bytes, switching latency, duplicate storage, and
coherent-write work are charged.

## Target and state

V1 freezes:

- `x86_64-pc-windows-msvc`;
- release mode, one pinned logical processor;
- `128` items and `4` Boolean dimensions;
- row representation: 128 four-bit states packed as two nibbles per byte
  (`64` bytes);
- plane representation: four `u128` masks (`64` bytes);
- eager dual representation: both forms (`128` bytes);
- canonical state digest after every workload.

The four dimensions are `present`, `claimed`, `complete`, and `failed`.

## Workloads

Each workload is deterministic and preregistered:

1. **Row lifecycle:** repeated item-local eligibility checks and guarded
   `claimed` updates over pseudorandom item ordinals.
2. **Plane eligibility:** repeated population masks:

   ```text
   selected AND present AND NOT (claimed OR complete OR failed)
   ```

   followed by plane-wide claimed updates.
3. **Phase shift:** one row-lifecycle phase followed by one plane-eligibility
   phase, with phase lengths swept through `16`, `64`, `256`, and `1024`
   operations.
4. **Alternating failure:** row and plane operations alternate every operation,
   forcing the selector's worst conversion schedule.

Inputs include sparse, medium, and dense active populations. Selection masks
use a frozen deterministic generator.

## Policies

| Policy | Behavior |
|---|---|
| `FIXED-ROW` | Keep only packed rows; derive every plane predicate from rows inside the kernel. |
| `FIXED-PLANE` | Keep only planes; reconstruct item state for every row-local operation. |
| `EAGER-DUAL` | Retain both forms and update both on every mutation. |
| `SELECTED` | Classify each complete preregistered phase before execution; convert only when the selected orientation changes. |
| `ORACLE` | Evaluation-only best policy per phase, including measured conversion cost. |

The selector uses only row-operation and plane-operation counts. State values,
addresses, outcomes, and measured candidate timings are unavailable to it.

## Conversion and byte accounting

Every row-to-plane or plane-to-row conversion:

- reads exactly `64` source bytes;
- writes exactly `64` destination bytes;
- reports elapsed conversion time;
- discards the old representation only after the new one is complete.

Peak live state during conversion is therefore `128` bytes. Eager dual stores
`128` bytes continuously. Output digests and benchmark bookkeeping are reported
separately.

Fixed-layout derived views are kernel work, not free conversion. Eager-dual
coherent counterpart writes are timed and counted.

## Measurement

For every density, workload, phase length, and policy:

- verify exact output before retaining timing;
- warm once;
- calibrate with 2x headroom (`40 ms` for accepted mode) and require at least
  `20 ms` retained median time per sample;
- retain at least `30` samples;
- report per-operation median, p5, p95, minimum, and MAD;
- report conversion count/time/bytes;
- report row and plane operations, coherent counterpart writes, derived-view
  work, resident bytes, and peak live bytes;
- randomize policy order with a recorded seed;
- prevent dead-code elimination with a state digest;
- rerun the complete result in a second process before admission.

Calibration admission uses the retained median. Minimum remains reported as
variance evidence but is not an all-samples threshold. The small-kernel lane
uses 2x headroom because a 25% probe margin did not survive ordinary
probe-to-retained frequency variation.

Warm-cache wall time is the V1 measured quantity. Cache counters and energy are
not inferred.

## Decision rule

Compare policies separately for every workload, density, and phase length.
Policy A dominates B when A has:

- no greater median total latency within the combined MAD/1% guard;
- no greater resident bytes;
- no greater peak live bytes;
- no greater conversion bytes;
- and at least one strict improvement.

`SELECTED` becomes a bright spot only when:

1. it is nondominated in both row-lifecycle and plane-eligibility fixtures;
2. it strictly dominates both fixed layouts in at least two materially
   distinct phase-shift lengths;
3. it does not lose to eager dual in every phase-shift fixture;
4. alternating access remains an explicit loss or tie;
5. a second process reproduces all dominance directions.

## Comparators

- MonetDB/X100 and column-store work establish that orientation changes CPU and
  memory behavior but materialization is not free.
- Direction-optimizing BFS establishes workload-conditioned switching using
  pre-outcome frontier structure.
- Database cracking establishes incremental workload-driven reorganization and
  the need to amortize conversion.

These are precedents, not Squarebit novelty claims.

## Boundaries

Unsupported:

- universal row/plane superiority;
- production database or graph-engine performance;
- online learned adaptation;
- concurrency, persistence, recovery, or transactional migration;
- physical two-axis access, energy, area, or device claims.

## Exit gate for WP-SQ-072

- all policies produce identical state;
- conversion bytes and lifetimes match the frozen representation;
- selector features are outcome-independent;
- favorable and alternating-loss fixtures are retained;
- two-process directions agree;
- no unresolved critical or major role finding;
- repository validation passes.
