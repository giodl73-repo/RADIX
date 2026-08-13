# Tagged Quantity and Provenance Specification

Status: frozen for WP-SQ-023 specification review

## Hypothesis

In a declared tagged-word mode, the X lane carries a numeric payload and the Y
lane carries a descriptor identifier. The pair may keep value and meaning
co-resident and may allow a registry lookup to select compatibility,
conversion, result-type, and provenance rules.

This is a typed interpretation of `SquareWord<N>`, not a new information source:
an N-cell word still contains exactly N payload bits plus N descriptor bits.
The strongest conventional control is an ordinary packed `(value,tag)` word or
struct with the same total capacity and atomicity boundary.

## Three distinct tag modes

Implementations MUST name one mode:

1. `CELL_TAG`: each Y coordinate labels its corresponding X bit, useful for
   validity, taint, or per-bit state.
2. `WORD_DESCRIPTOR`: all N Y coordinates form one N-bit descriptor identifier
   for the complete X-lane number.
3. `PARTITIONED_DESCRIPTOR`: declared Y bit fields independently encode such
   items as unit, source, quality, or registry namespace.

The initial numeric design uses `WORD_DESCRIPTOR`. It MUST NOT silently treat
individual Y bits as independent tags.

## Descriptor meaning

A descriptor is an immutable registry record addressed by `(registry_id,
registry_version,descriptor_id)`. At minimum it separates:

- quantity kind, such as length, thermodynamic-temperature point, or
  temperature interval;
- seven SI dimensional exponents ordered `(T,L,M,I,Theta,N,J)`;
- unit identifier and symbol;
- exact scale and affine offset to a declared canonical unit;
- numeric encoding, signedness, fixed-point quantum, and valid range;
- source/provenance identifier;
- quality/status policy;
- rounding and overflow policy.

The SI dimension vector is necessary but not sufficient. Distinct quantity
kinds may share a dimension, and an absolute temperature point is not
interchangeable with a temperature interval.

## Compatibility

### Addition and subtraction

Operands MUST have compatible quantity kinds and equal SI dimension vectors.
The registry selects a target unit, converts operands, applies checked numeric
arithmetic, and selects a result descriptor. Length plus time is rejected.
Meters plus centimeters is allowed after conversion. Temperature-point plus
temperature-point is normally rejected; point minus point yields an interval;
point plus interval yields a point.

### Comparison

Comparison requires compatible kinds, conversion to an exact common scale or a
declared rounding policy, and explicit handling of invalid or missing values.

### Multiplication and division

Dimensional exponents add or subtract. Affine point units MUST first convert to
an absolute canonical representation. The result descriptor must exist or be
constructed under a declared registry policy; lookup failure is not a
dimensionless fallback.

## Conversion lookup

A lookup returns a checked transform, not necessarily the converted value:

```text
target = (source * scale_num + offset_num) / denominator
```

The implementation MUST detect overflow, division by zero, non-integral exact
results, and out-of-range targets. Rounding is forbidden unless a named mode is
selected. A complete value-to-value lookup is allowed only for a bounded domain
whose table size is charged.

Conversions depend on unit semantics, not source identity. Source policy is a
separate decision that may require equal sources, preserve one source, or form
a derived provenance record.

## Source and provenance

Different sources are manageable but not automatically interchangeable.
Combining them MUST select one policy:

- `REQUIRE_SAME_SOURCE`;
- `PRESERVE_LEFT` or `PRESERVE_RIGHT`, with an explicit loss record;
- `DERIVE_PROVENANCE`, creating or looking up a descriptor whose lineage names
  both inputs and the operation;
- `REJECT`.

Source also interacts with uncertainty and correlation. Two readings from the
same instrument are not necessarily independent; a descriptor tag alone does
not supply an uncertainty model.

## Registry integrity

Raw descriptor IDs have no stable meaning without registry identity and
version. Persisted or transmitted values MUST bind those fields or a registry
content hash. Unknown, revoked, or mismatched descriptors fail closed.
Registries MUST prevent duplicate identifiers with divergent meanings and must
define whether derived descriptors are interned, bounded, or evicted.

## Atomicity boundary

One atomic Squarebit can keep one payload bit and one tag bit coherent. An
N-cell `WORD_DESCRIPTOR` requires atomicity across the complete `SquareWord<N>`
to keep an N-bit number and N-bit descriptor coherent. Per-cell atomicity does
not provide that guarantee. Compare against an ordinary atomic `2N`-bit packed
word and seqlock/versioned-struct controls.

## First reference scope

Before a general registry, implement a bounded exact reference with:

- signed integer payloads;
- length units metre, centimetre, and millimetre;
- thermodynamic-temperature points in centikelvin and degrees Celsius at 0.01
  resolution;
- temperature intervals kept distinct from points;
- two source identifiers plus derived provenance;
- exact conversion, add/subtract compatibility, typed failures, and exhaustive
  small-domain round trips.

The reference MUST use Rust and MUST keep registry semantics separate from the
raw `SquareWord` storage representation.

## Evidence and controls

Experiments compare:

- tagged Squareword mode;
- ordinary packed value/tag word;
- conventional typed struct or units-of-measure library;
- explicit untagged conversion code as a negative safety control.

Report tag bits, registry storage and lookups, conversion arithmetic, overflow
checks, descriptor creation, synchronization, and data movement. Type errors
caught by an API are not evidence of physical reliability or reduced human
defect rate.

## Admission gate

No code is admitted until review confirms lane mode, SI dimension order,
quantity-kind rules, affine conversion, numeric/rounding policy, provenance,
registry versioning, atomicity scope, and strongest conventional controls.
