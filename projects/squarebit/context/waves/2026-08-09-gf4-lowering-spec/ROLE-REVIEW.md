# WP-SQ-016 Role Review

Date: 2026-08-09

Artifacts reviewed: `specs/GF4-LOWERING.md`, `specs/GF4.md`,
`specs/COST-MODEL.md`, and this wave record.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | Expanding the three-product formula yields the normative constant and alpha coefficients; all three models have the same field result. |
| Information Theory Auditor | pass | Every model consumes and produces one two-bit symbol; the LUT contains 16 two-bit results, exactly 32 static bits. |
| Computer Architecture Realist | pass | AND, XOR, packed XOR, lookup, field operation, and gate depth remain separate; no event is assumed to be one instruction or cycle. |
| Device Physics Reviewer | defer | Gate and memory weights, fan-in realization, wiring, sensing, and native cross-axis coupling remain WP-SQ-004 work. |
| Experimental Methodologist | pass | Exhaustive scalar agreement, matrix oracle agreement, exact count fixtures, and a declared accumulator convention make the trace falsifiable. |
| Prior-Art & Novelty Auditor | pass | The factorization is presented as ordinary field/polynomial arithmetic, not Squarebit novelty. |
| Reliability Steward | defer | Logic faults, lookup corruption, symbol errors, and detection are outside a deterministic correctness trace. |
| Algorithm Researcher | pass | Scalar and rectangular matrix traces isolate the first cross-axis kernel without prematurely adding elimination or codes. |
| ISA & Compiler Designer | defer | Compiler lowering, vectorization, instruction selection, and table/shuffle implementations require the later performance wave. |
| Notation & Semantics Editor | pass | Field coefficients, matrix axes, representation models, and cost columns are unambiguous. |
| Benchmark Numeracy Checker | pass | Matrix multiply counts use `R*C*K` products, `R*K*(C-1)` additions, `2RCK` loads, and `RK` stores under a named naive loop. |
| Research Integrity & Provenance | pass | The expected result is a trade or incomparability, and null results are explicitly admissible. |
| Fault & Security Boundary | defer | LUT address timing and side channels require a concrete implementation rather than this abstract lookup event. |
| Library Maintainer | pass | The trace can reuse the admitted `Gf4` and dimension-safe matrix types without changing their semantics. |
| Research Panel | pass | The design asks a bounded architectural question and retains the strongest obvious conventional controls. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| GFL-001 | major | Saving one AND could be advertised as an unconditional win. | Closed: the three-product form spends one additional XOR and ties binary-gate depth. |
| GFL-002 | major | A lookup could be counted as one gate or one universally cheap operation. | Closed: its latency and implementation remain unspecified and incomparable. |
| GFL-003 | major | Matrix accumulation could charge an unnecessary add-to-zero. | Closed: the first product initializes each output, leaving `C-1` additions. |
| GFL-004 | major | Packed and coefficient XORs could be summed as identical events. | Closed: separate cost columns preserve representation semantics. |
| GFL-005 | minor | Multi-input XOR notation could hide fan-in assumptions. | Closed: depth uses binary fan-in and maximum output path. |

## Fixed point

WP-SQ-016 is admitted. There are no unresolved critical or major findings.
Rust trace implementation remains held for WP-SQ-017. Physical, optimized,
security, reliability, and performance claims remain deferred.
