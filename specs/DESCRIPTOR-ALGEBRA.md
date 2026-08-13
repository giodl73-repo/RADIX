# Descriptor Algebra and Precision Specification

Status: frozen for WP-SQ-025 specification review

## Purpose

Extend tagged quantities from unit/source dispatch to an explicit semantic ALU
whose rule key is

```text
(operation, left_descriptor, right_descriptor, context)
```

and whose rule result contains

```text
(left_transform, right_transform, numeric_kernel,
 result_descriptor, provenance_action, precision_action)
```

This structure has substantial tagged-architecture and units-of-measure prior
art. Squarebit investigates one particular co-resident X/Y realization and does
not claim invention of tag propagation, rule caches, descriptor machines,
capabilities, dimensional typing, or significant-figure arithmetic.

## Descriptor components

The Y-lane descriptor MUST keep these orthogonal fields distinct:

- quantity kind and SI dimension vector;
- unit and exact canonical transform;
- source/provenance;
- representation quantum or decimal resolution;
- reported significant-digit count;
- measurement-uncertainty reference, when present;
- validity/quality policy;
- registry identity and version supplied by the envelope/context.

A compact Y encoding MAY partition bits directly or intern the complete record
behind an identifier. Field allocation and registry indirection are separate
models with separate storage and lookup costs.

## Precision states

The bounded model distinguishes:

1. `EXACT`: arithmetic or defined constants with no measurement precision
   claim.
2. `REPORTED`: a displayed decimal resolution and optional significant-digit
   count, without a probabilistic uncertainty claim.
3. `MEASURED`: a value linked to a declared uncertainty descriptor and coverage
   semantics.
4. `UNKNOWN`: precision metadata absent; operations must not invent it.

Significant digits MUST NOT be treated as measurement uncertainty. A count such
as three significant digits does not identify instrument resolution,
distribution, correlation, or coverage probability.

## Propagation policies

Every operation selects a named policy. There is no universal implicit rule.

### Exact conversion

Exact defined conversion factors preserve underlying information. A display
policy may change the printed significant-digit count to avoid either losing or
inventing apparent precision. Internal arithmetic SHOULD retain guard digits
and round once at a declared reporting boundary.

### Addition and subtraction

Reported results depend primarily on the least precise decimal place or a
declared uncertainty model, not simply the smaller significant-digit count.
Point/interval and unit conversion occur before precision propagation.

### Multiplication and division

A classroom policy MAY select the smaller operand significant-digit count, but
it MUST be labeled `SCHOOLBOOK_SIGFIG`, not measurement-uncertainty propagation.
A measured policy propagates the referenced uncertainty model and source
correlation instead.

### Comparison

Numeric ordering and distinguishability are separate results. Equal converted
central values do not imply measurements are statistically indistinguishable,
and overlapping uncertainty intervals do not make numeric ordering undefined
unless the selected comparison contract says so.

## Semantic rule outcomes

A descriptor rule returns one of:

- `EXECUTE`, with conversions, numeric kernel, result descriptor, provenance,
  and precision actions;
- `REJECT_INCOMPATIBLE`;
- `REJECT_POLICY`;
- `NEEDS_REGISTRY`, for a missing derived descriptor;
- `NEEDS_ROUNDING`, when exact representation is impossible;
- `NEEDS_UNCERTAINTY_MODEL`, when a measured result was requested without one.

Rule lookup must fail closed. It cannot silently coerce to an untyped number or
drop source, uncertainty, precision, or unit metadata.

## Prior-art boundary

Required controls include:

- Burroughs-style tagged and descriptor architectures;
- programmable tag propagation such as PUMP;
- CHERI-style protected validity tags and capability metadata;
- static units-of-measure type systems;
- ordinary packed tagged values and dynamic-language tag dispatch;
- software measurement/uncertainty libraries.

The current differentiating hypothesis is limited to symmetric Boolean X/Y
axes, possible partial-axis access, and reuse of the dimensional-bit primitive
across field, geometry, atomic-state, and descriptor modes. These properties
remain architectural hypotheses until matched implementation evidence exists.

## First precision reference

The next Rust work package may extend the bounded registry with:

- `ReportedPrecision { significant_digits, decimal_resolution_exponent }`;
- `Exact` and `Unknown` states;
- exact-conversion metadata preservation;
- explicit final-report rounding with ties-to-even;
- addition/subtraction resolution planning;
- a `SCHOOLBOOK_SIGFIG` multiply/divide planning control without claiming an
  uncertainty result.

Measured uncertainty propagation remains held until its correlation, coverage,
distribution, and source semantics are separately specified.

## Admission gate

No precision code is admitted until review confirms significant digits,
resolution, uncertainty, and quality are distinct; propagation is policy-based;
rounding occurs once at a named boundary; prior art is preserved; and the
Squarebit contribution is not described as generic tag-processing novelty.
