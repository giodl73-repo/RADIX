# LLM Grouped Low-Bit Dot-Product Specification

Status: **implemented** (`WP-SQ-051`, `WP-SQ-052`)

## Purpose

Test whether two exposed axes reduce logical work in a groupwise quantized dot
product after the strongest conventional bitplane factorization is admitted.
This is an exact integer reference experiment, not a runtime benchmark.

## Frozen identity

For one nonempty group with activations `a[j]`, Squarebit coordinates
`(x[j], y[j])`, and one shared additive codebook,

```text
w[j] = base + x[j]*dx + y[j]*dy
```

the direct dot product equals

```text
base * sum_j(a[j])
  + dx * sum_{j:x[j]=1}(a[j])
  + dy * sum_{j:y[j]=1}(a[j]).
```

For an interaction codebook, add

```text
dxy * sum_{j:x[j]=1 and y[j]=1}(a[j]).
```

All sums, products, and result combinations use checked `i128` arithmetic.

## Required lowerings

1. **Direct lookup**: reconstruct and multiply every weight independently.
2. **Squarebit axis factorization**: read the two declared coordinates and
   form shared activation sums.
3. **Packed two-bit bitplane factorization**: extract bits zero and one from a
   conventional ordinal `u8` index and form the identical shared sums.
4. **Squarebit interaction factorization**: form the additional `x AND y`
   activation sum and fourth coefficient product.

Packed indices outside `0..=3` fail before producing a trace. Empty groups fail
explicitly. Codebook coefficients are inputs and their fitting cost is outside
this wave.

## Cost vector

Every lowering reports unweighted counts for:

- Squarebit-index reads and packed-index reads;
- lookup reads;
- axis tests and packed bit extractions;
- interaction evaluations;
- activation-sum additions;
- per-weight activation multiplications;
- shared coefficient multiplications;
- final result additions.

The axis and packed-bitplane algorithms must expose identical arithmetic counts
for the same coordinates. Only their declared access primitives may differ.
No count has a physical unit or an implicit weight.

## Required controls

- direct, axis, and packed-bitplane equality for every length-four index vector
  and a fixed mixed-sign activation vector (`4^4 = 256` cases);
- direct and interaction equality for a nonseparable codebook;
- exact retained counts for all-zero, all-one, and mixed coordinate fixtures;
- invalid packed index and empty-group rejection;
- checked overflow in activation sums and final accumulation;
- a null-result assertion that no unweighted algorithmic advantage separates
  Squarebit axes from conventional packed bitplanes.

## Interpretation boundary

Agreement establishes that Squarebit can execute the same groupwise low-bit
factorization. Equal arithmetic vectors establish that the factorization is not
unique to Squarebit. A remaining advantage requires sourced or measured costs
for axis sensing versus packed extraction, memory movement, vectorization, and
group metadata. Model accuracy and perplexity remain untested.

## Exit gate for WP-SQ-052

- all executable work is Rust;
- compatible lowerings return identical exact results;
- packed-bitplane parity remains visible as a negative control;
- all failures are typed and fail before partial output;
- no unresolved critical or major role finding;
- all repository validation gates pass.
