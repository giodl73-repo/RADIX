# WP-SQ-015 Role Review

Date: 2026-08-09

Artifacts reviewed: `src/gf4.rs`, `tests/gf4.rs`, `specs/GF4.md`, README and
context updates, and the WP-SQ-015 wave documents.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | All field axioms are exhaustive over four values; the multiplication table, inverses, and characteristic-two subtraction agree with the frozen polynomial basis. |
| Information Theory Auditor | pass | Conversion is one-to-one between one two-bit Squarebit and one four-value field symbol; matrices do not change capacity. |
| Computer Architecture Realist | pass | The code is a semantic oracle, not evidence of a native field gate, matrix unit, routing advantage, or atomic aggregate. |
| Device Physics Reviewer | defer | WP-SQ-004 owns realization of the three coefficient products, reductions, sensing, and writing. |
| Experimental Methodologist | pass | Exhaustive scalar laws, an independent multiplication table, hand matrix fixtures, identities, transpose law, and grid round trip provide discriminating controls. |
| Prior-Art & Novelty Auditor | pass | The implementation and documentation continue to label GF(4), linear algebra, and application areas as established. |
| Reliability Steward | defer | Field-symbol and axis fault models, erasures, decoding, and correction overhead remain future work. |
| Algorithm Researcher | pass | Rectangular products and matrix-vector execution are sufficient oracles for the next lowering bakeoff. |
| ISA & Compiler Designer | pass | Separate types make algebra selection explicit; compile-time inner dimensions constrain matrix products. |
| Notation & Semantics Editor | pass | X/constant, Y/alpha, packed value, display order, and matrix row/column retain distinct meanings. |
| Benchmark Numeracy Checker | defer | WP-SQ-016 must trace abstract field operations and their Boolean, lookup, memory, and layout lowerings separately. |
| Research Integrity & Provenance | pass | The first validation exposed two incorrect hand-calculated expected products; the field table and implementation agreed, fixtures were corrected, and no favorable result was inferred. |
| Fault & Security Boundary | pass | This branch has no unsafe code or data-dependent table lookup; later optimized tables require timing review. |
| Library Maintainer | pass | Invalid scalar values, zero dimensions, invalid addresses, and division by zero are typed; public matrices preserve their nonzero-dimension invariant. |
| Research Panel | pass | The reference faithfully instantiates the admitted algebra while keeping architecture and performance questions open. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| GFR-001 | major | Operator code could silently use modulo-four multiplication. | Closed: exhaustive table and field laws prove polynomial-basis multiplication. |
| GFR-002 | major | Matrix multiplication could transpose or flatten dimensions implicitly. | Closed: rectangular fixtures, compile-time inner shape, transpose-product law, and explicit `(C,R)` API validate the mapping. |
| GFR-003 | major | SquareGrid conversion could swap X/Y or row/column. | Closed: both Boolean planes and the complete 2-by-2 round trip are tested. |
| GFR-004 | minor | Two hand-worked product expectations disagreed with the implementation. | Closed: independent scalar table checks showed the expectations were wrong; corrected products now agree through matrix-vector and single-column paths. |
| GFR-005 | minor | Rust arithmetic traits may suggest machine-native operations. | Closed: documentation calls the code a reference model and the next wave must expose every lowering cost. |

## Fixed point

WP-SQ-015 is admitted. There are no unresolved critical or major findings.
Performance lowering, Gaussian elimination, coding, reliability, ISA, and
physical realization remain held for separately specified work.

## Validation record

```text
cargo fmt --check                                 pass
cargo clippy --all-targets --all-features         pass
cargo test --all-targets                          pass (55 integration tests)
check_roles.py .                                  pass
git diff --check                                  pass
```
