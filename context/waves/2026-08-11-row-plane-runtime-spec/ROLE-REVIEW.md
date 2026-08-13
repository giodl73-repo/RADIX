# WP-SQ-071 Role Review

Date: 2026-08-11

Artifacts reviewed: `specs/ROW-PLANE-RUNTIME-BAKEOFF.md`, existing bounded-view,
feature-policy, switching, and state-lowering references, and this wave record.

## Disposition

| Role or lens | Result | Finding or rationale |
|---|---|---|
| Computer Architecture Realist | pass | Packed rows, bitplanes, eager dual, conversion lifetimes, coherent writes, and resident/peak bytes are explicit. |
| Algorithm Researcher | pass | Row-local and population-wide operations exercise genuinely opposing orientations; alternating access can falsify selection. |
| Experimental Methodologist | pass | Density and phase-length sweeps provide materially distinct fixtures; second-process reproduction is additional evidence. |
| Benchmark Numeracy Checker | pass | Per-operation distributions, exact conversion bytes, MAD guards, and separate memory dimensions avoid a weighted score. |
| Reliability Steward | pass | Every policy is checked against one canonical state digest before timing; malformed dimensions and nonfinite timing fail closed. |
| Research Integrity & Provenance | pass | Conventional database and graph precedents remain controls; no novelty or physical claim is attached. |
| Skeptical simplicity lens | pass | Four policies and four workload families are sufficient; no learned model, plugin surface, or generalized scheduler is introduced. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| RPR-001 | critical | A selector could appear faster by treating orientation conversion as free. | Closed: every conversion reads and writes 64 bytes, retains 128 peak live bytes, and reports measured time. |
| RPR-002 | major | Byte-per-item rows could weaken the packed-row control. | Closed: two four-bit rows are packed per byte. |
| RPR-003 | major | Eager dual could omit counterpart maintenance. | Closed: every mutation updates both forms and reports coherent counterpart writes. |
| RPR-004 | major | Feature selection could leak measured outcomes. | Closed: selection uses only preregistered row/plane operation counts. |
| RPR-005 | major | One favorable phase length could be promoted as robust. | Closed: four phase lengths, three densities, opposing owner fixtures, alternating failure, and second-process reproduction are required. |

## Fixed point

WP-SQ-071 is admitted for a bounded WP-SQ-072 Rust implementation. No runtime
advantage is claimed before the measured two-process result.
