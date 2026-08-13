# View Trace Text Format V1

Status: frozen by WP-SQ-041 and implemented by WP-SQ-042.

## Purpose

Define a dependency-free canonical text representation for
`ViewTraceCorpus<I,D>` that can be parsed under explicit resource limits before
arbitrary traces enter replay or Pareto analysis.

Serialization improves reproducibility and custody. It does not authenticate a
source, prove representativeness, make captured data physical measurement, or
make untrusted input safe outside the declared parser boundary.

## Canonical grammar

Canonical output is UTF-8 with LF line endings and lowercase hexadecimal.
There are no comments, blank lines, optional fields, or insignificant tokens.

```text
squarebit-view-corpus-v1
shape <items-decimal> <dimensions-decimal>
corpus-id <utf8-hex>
records <record-count-decimal>
trace-id <utf8-hex>
origin synthetic|captured|transcribed
source <utf8-hex>
rows <row-0-hex> ... <row-I-1-hex>
operations <operation-count-decimal>
read-row <item-decimal>
read-plane <dimension-decimal>
replace-row <item-decimal> <value-hex>
replace-plane <dimension-decimal> <item-mask-hex>
end-trace
...
end-corpus
```

`utf8-hex` is the lowercase hexadecimal encoding of the nonempty UTF-8 byte
sequence. Numeric hex has no `0x` prefix and uses canonical lowercase digits;
zero is `0`. A trace contains exactly its declared number of operation lines,
and the corpus contains exactly its declared number of traces. Shape MUST equal
the parser's compile-time `I,D`; rows and operation values are reconstructed
through the existing typed validators.

The parser MAY accept CRLF as an input transport newline, but serialization
always emits LF. Unknown, reordered, duplicate, missing, trailing, noncanonical,
or malformed tokens fail the complete parse.

## Resource limits

Parsing requires an explicit `ViewCorpusTextLimits` with positive maxima for:

- input bytes;
- records;
- operations per trace;
- operations across the corpus;
- decoded bytes in each metadata field.

The byte limit is checked before line/token processing. Declared counts are
checked before allocation/iteration. Encoded metadata length is bounded before
hex decoding. Count arithmetic is checked. A limit violation, syntax error, or
typed corpus error returns no corpus.

These controls bound admitted input size; they are not a proof against all
denial-of-service conditions and do not provide cryptographic integrity.

## Round trip and verification obligations

- every admitted in-memory corpus serializes, parses, and reserializes to the
  identical canonical byte string;
- parsed corpus equals the original typed corpus;
- CRLF transport parses to canonical LF output;
- exact `I,D`, record count, row count, and operation count are enforced;
- every operation form round-trips;
- empty/invalid limits fail before parsing;
- oversized input, metadata, records, per-trace operations, and total
  operations fail at their own limit;
- invalid UTF-8 hex, odd/noncanonical hex, numeric overflow, unknown tokens,
  trailing lines, out-of-range rows/addresses/masks, and duplicate trace IDs
  fail closed;
- a successful parsed corpus remains analyzable by the eager-controlled corpus
  analyzer.

## Claim boundary

Established: length/count limits, canonical encodings, strict parsing, and
round-trip tests are conventional interchange controls.

Implemented: canonical serialization, bounded strict parsing, typed
reconstruction, and adversarial format controls.

Unsupported: source authentication, cryptographic integrity, signature or
digest custody, representative workloads, safe arbitrary file-system access,
complete denial-of-service resistance, prediction, automatic selection,
runtime, hardware, physical, atomicity, security, reduced-defect, or novelty
claims.
