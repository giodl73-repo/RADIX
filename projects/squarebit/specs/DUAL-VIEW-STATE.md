# Dual-View State Coherence Specification

Status: frozen by WP-SQ-031 and implemented by WP-SQ-032.

## Question

Can a state store make both item rows and population planes directly available
without hiding the storage and write cost of keeping redundant views coherent?

## Policies

For `S in B^(I x D)`, compare:

| Policy | Authoritative storage | Stored representation bits |
|---|---|---:|
| row-only | `I` packed `D`-bit rows | `I * D` |
| plane-only | `D` packed `I`-bit planes | `I * D` |
| eager dual | both rows and planes | `2 * I * D` |

The first reference bounds both axes to 128 so every packed row and plane fits
one `u128`. Construction and final canonical conversion are outside the
operation trace but storage capacity is never excluded.

## Operation language

A deterministic program is a sequence of:

```text
read_row(item)
read_plane(dimension)
replace_row(item, DimBit<D>)
replace_plane(dimension, item_mask)
```

Reads append an exact typed observation. Writes append no observation. Program
order is strict and every later operation sees all earlier writes.

An item mask MUST contain no bit outside `0..I`. Invalid item, dimension, mask,
or unsupported shape MUST fail before executing any operation. The program is
therefore all-or-nothing with respect to validation in the deterministic
reference. This is not a hardware transaction claim.

## Lowering semantics

### Row-only

- row read: direct;
- plane read: extract one bit from every row;
- row replacement: direct;
- plane replacement: update that bit in every row.

### Plane-only

- row read: extract one bit from every plane;
- plane read: direct;
- row replacement: update that item's bit in every plane;
- plane replacement: direct.

### Eager dual

- both reads are direct;
- row replacement reads the old row, writes the row, and updates only planes
  whose bits changed;
- plane replacement reads the old plane, writes the plane, and updates only
  rows whose bits changed;
- after every operation, `row[i][d] == plane[d][i]` MUST hold.

Skipping unchanged counterpart writes is an admitted optimization, but the old
authoritative view read required to discover changes is counted.

## Cost vector

Each trace reports:

- stored representation bits;
- row reads and writes;
- plane-word reads and writes;
- extracted or inserted cell bits;
- changed counterpart entries;
- read observations;
- validated operations;
- setup and result conversion as explicit exclusions.

These are unweighted representation events, not instructions, latency,
bandwidth, energy, area, or physical cells. A weighted aggregate is forbidden
without a later sourced architecture model.

## Verification obligations

- every policy returns identical observations and final canonical state;
- every two-item/two-dimension initial state and every valid operation pair is
  exhaustively checked;
- eager-dual coherence is checked after every operation, not only at program
  end;
- invalid programs fail before their first write or observation;
- pure row, pure plane, mixed-read, row-write, and plane-write fixtures retain
  their complete event vectors;
- storage duplication and excluded construction/conversion remain visible.

## Claim boundary

Implemented: deterministic row-only, plane-only, and eager-dual Rust traces;
full-program validation; ordered observations; per-operation eager coherence
checks; and unweighted storage/access/update costs.

Hypothesized: a physical multidimensional state organization may expose both
orientations with less duplication or routing than an ordinary redundant
binary index.

Unsupported: free dual access, atomic multi-copy updates, runtime or physical
advantage, cache-coherence equivalence, reduced defects, extra information
capacity, or novelty of redundant/materialized views.
