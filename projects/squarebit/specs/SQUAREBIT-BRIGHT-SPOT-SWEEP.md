# Squarebit Bright-Spot Sweep Specification

Status: **specified** (`WP-SQ-069`)

## Purpose

Search across existing Squarebit algorithms and representations for narrow,
reproducible advantages without launching another broad implementation program.

The sweep is an evidence index, not a weighted winner score. It promotes only
candidates that survive the strongest ordinary packed, bit-sliced, SIMD,
radix, lookup, or atomic control applicable to the workload.

## Question

Where does an exposed product state `(x,y)` improve a declared resource because
both axes remain independently useful throughout the workload?

Merely storing two bits, naming bitplanes as axes, or expressing a familiar
four-state algorithm does not qualify.

## Candidate representation classes

1. packed two-bit rows;
2. independent X/Y bitplanes;
3. eager row-plus-plane dual views;
4. lazy or capacity-bounded secondary views;
5. sparse active-axis lists;
6. additive scalar codebooks;
7. unrestricted and interaction codebooks;
8. paired numeric/complex lanes;
9. typed GF(4) coefficient planes;
10. value/status or payload/descriptor pairs;
11. spatial SquareGrid planes;
12. guarded full-cell and per-axis atomic state.

## Workload families

- search, comparison sort, and radix sort;
- queue and lifecycle state machines;
- graph frontier, visited, eligibility, and workflow claims;
- row-oriented, plane-oriented, mixed, phased, and hot-set state access;
- GF(4) multiplication, elimination, coding, and recovery;
- paired integer and complex arithmetic;
- tagged conversion and provenance checks;
- four-state LLM fitting, quality, and kernels;
- Boolean grid morphology, neighborhoods, and wavefronts;
- per-axis, correlated, and transition fault injection.

## Evidence classes

| Class | Requirement |
|---|---|
| `bright` | Strictly nondominated against every strong control in at least two materially distinct preregistered fixtures, with conversion and temporary work charged and any measured result independently reproduced. |
| `conditional` | Exact Pareto or break-even region exists, but the result depends on workload mix, density, reuse, or unsourced physical coefficients. |
| `semantic` | The representation improves correctness structure, composability, or inspectability, but no performance/resource advantage is established. |
| `null` | Strong conventional control ties or dominates the candidate. |
| `untested` | Semantics exist, but the discriminating matched experiment has not run. |

No candidate becomes `bright` from operation counts alone when an applicable
wall-time, instruction, transfer, or physical cost remains unmeasured.

## Promotion gates

Every promoted candidate must pass:

1. **Structural fit:** both axes are independently queried, updated, or reduced.
2. **Control strength:** the strongest packed/SIMD/word-CAS/radix/table control
   receives the same algebraic optimization.
3. **Correctness:** outputs match an independent owner on all retained inputs.
4. **Accounting:** packing, conversion, metadata, temporary storage,
   synchronization, and migration are explicit.
5. **Robustness:** the result survives at least two materially distinct
   preregistered sizes, densities, or access mixes. Repeating one fixture in a
   second process is required for measured reproducibility but does not count
   as a second fixture.
6. **Claim boundary:** semantic, architectural, measured CPU, simulated
   physical, and measured physical evidence remain separate.

## Priority rule

New implementation effort is limited to candidates that are currently
`conditional` or `untested` and have a concrete falsification test costing less
than the active K7 full-matrix run.

The first promoted tests are:

1. guarded flip against optimized word CAS;
2. sparse graph/predicate density sweep across packed rows, bitplanes, and
   sparse planes;
3. mixed-orientation state policy with measured conversion/switching cost.

Grid morphology, complex SIMD, and complete GF(4) pipeline timing remain the
next reserve set. Search, radix, grouped-dot axis naming, and queue exchange
remain mandatory null controls.

## Exit gate for WP-SQ-070

- every existing admitted result maps to one evidence class;
- favorable and unfavorable evidence are both retained;
- no weighted universal score is emitted;
- top candidates name one cheapest discriminating experiment;
- no unresolved critical or major role finding;
- repository documentation and role checks pass.
