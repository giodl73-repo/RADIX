# WP-SQ-075 Role Review

Date: 2026-08-13

## Disposition

| Role or lens | Result | Finding or rationale |
|---|---|---|
| Computer Architecture Realist | pass | Packed CAS is the primary owner; fetch-XOR is restricted to an immutable known-matching guard; the ideal primitive is not presented as an existing ISA operation. |
| Experimental Methodologist | pass | Exhaustive tables, deterministic barriers, stable and changing guards, symmetry, full-state interference, and bounded linearizability checks separate semantics from scheduler luck. |
| Formal Algebra Steward | pass | Guard, target, previous state, current state, mismatch, and symmetric-axis behavior have one frozen transition rule. |
| ISA & Compiler Designer | pass | Loads, masks, branches, weak CAS retries, memory orders, returned observations, and the lowering boundary remain explicit. |
| Reliability Steward | pass | Torn states, lost flips, per-thread completion, one-bit ABA, and guard epochs are mandatory checks. |
| Benchmark Numeracy Checker | pass | Loads, observations, attempts, failures, writes, branches, locks, and completion distributions remain separate without a weighted score. |
| Research Integrity & Provenance | pass | CAS, fetch-XOR, locks, and split atomics remain conventional prior art and controls; no native-device or novelty claim is admitted. |
| Skeptical simplicity lens | pass | The experiment reuses the existing atomic owner and adds only bounded histories, checking, accounting, and reporting. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| GFA-001 | critical | A stable-guard fetch-XOR result could be generalized to histories where the guard changes concurrently. | Closed: fetch-XOR is admitted only when the guard is immutable and known to match; guard-close and reopen fixtures require packed CAS or a true guarded primitive. |
| GFA-002 | critical | A symbolic one-step primitive could be reported as measured CPU or device evidence. | Closed: `IDEAL-GUARDED-FLIP` is a hypothetical lower bound and cannot receive physical or measured promotion in WP-SQ-076. |
| GFA-003 | major | Final parity alone could hide non-linearizable accepted flips around guard changes. | Closed: every operation retains invocation/response epochs and coherent return state for bounded history checking. |
| GFA-004 | major | The `AtomicSquarebit` wrapper could appear distinct although it is implemented by the same packed CAS owner. | Closed: exact alias identity is an admission gate; divergence is a benchmark defect. |
| GFA-005 | major | One extra axis could be described as solving ABA. | Closed: a required wraparound history demonstrates that a one-bit generation repeats immediately. |
| GFA-006 | major | Memory-order correctness could be inferred from coherent local state alone. | Closed: release/acquire payload publication and invalid-order rejection remain explicit, separate tests. |

## Fixed point

WP-SQ-075 is admitted for a bounded WP-SQ-076 Rust reference. No native atomic,
CPU, coherence, circuit, device, energy, area, or progress claim is admitted.
