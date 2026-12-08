# WP-SQ-020 Role Review

Date: 2026-08-09

Artifacts reviewed: `specs/GF4-ERASURE-42.md`, `specs/GF4-ELIMINATION.md`,
`specs/GF4.md`, `docs/GF4-MATRICES.md`, and this wave record.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | Every pair among the four generator rows has nonzero determinant; the augmented orientation and recovered systematic coordinates are correct. |
| Information Theory Auditor | pass | Two GF(4) symbols carry four message bits; four code symbols occupy eight bits, giving rate one-half without creating information. |
| Computer Architecture Realist | pass | Encoding and recovery are semantic workloads; no native matrix, inverse, routing, or reliability advantage is inferred. |
| Device Physics Reviewer | defer | Storage faults, erased-cell signaling, sensing, and physical recovery cost require a device/channel model. |
| Experimental Methodologist | pass | All messages, erasure masks, survivor pairs, backends, shortage cases, and single corruptions of a complete word are preregistered. |
| Prior-Art & Novelty Auditor | pass | Linear finite-field erasure coding is explicitly established prior art; the generator is a small test fixture. |
| Reliability Steward | pass | Known erasure recovery is distinguished from unknown error detection and correction; guarantees are bounded exactly. |
| Algorithm Researcher | pass | The workload joins matrix encoding, rank, inversion, elimination, and validation in a useful end-to-end kernel. |
| ISA & Compiler Designer | pass | Backend selection affects only admitted arithmetic lowering; recovery semantics and outputs remain fixed. |
| Notation & Semantics Editor | pass | Message, generator rows, codeword positions, erasures, survivors, and augmented columns are unambiguous. |
| Benchmark Numeracy Checker | pass | Rate, bit capacity, six survivor pairs, 16 messages, and 16 masks are explicit; performance accounting remains held. |
| Research Integrity & Provenance | pass | The wave claims neither code invention nor hardware benefit and retains failure cases. |
| Fault & Security Boundary | pass | Inconsistency reports the first index deterministically; unknown-error correction and adversarial authenticity remain out of scope. |
| Library Maintainer | pass | Fixed sizes provide a small stable API while errors prevent partial or guessed recovery. |
| Research Panel | pass | This is the first end-to-end application that demonstrates why field semantics are useful without overstating the architecture. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| GEC-001 | major | “Four-of-two” could imply any two arbitrary values recover rather than code-consistent survivors. | Closed: the guarantee requires two correct survivors from the declared codeword. |
| GEC-002 | major | Using only the first two survivors could ignore corrupted extras. | Closed: every supplied symbol is checked against the reconstructed codeword. |
| GEC-003 | major | Detection could be misrepresented as unknown-error correction. | Closed: inconsistency is reported without guessing a corrected message. |
| GEC-004 | major | Redundancy could be described as increased information. | Closed: four message bits occupy eight stored bits at rate one-half. |
| GEC-005 | minor | Backend trace could omit encoding and checking but still be called end-to-end performance. | Closed: the first wave is correctness-only and explicitly excludes such a comparison. |

## Fixed point

WP-SQ-020 is admitted. There are no unresolved critical or major findings.
Rust implementation remains held for WP-SQ-021. General coding, error
correction, channel, physical, performance, and novelty claims remain deferred.
