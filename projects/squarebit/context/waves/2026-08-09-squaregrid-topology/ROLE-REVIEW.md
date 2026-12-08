# WP-SQ-012 Role Review

Date: 2026-08-09

Artifacts reviewed: `docs/TOPOLOGY.md`, `specs/SQUAREGRID.md`, the amended
algorithm roadmap, and the held search/sort control wave.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | `SquareGrid<W,H>` is `(B^2)^(WH)`; topology, serialization, planes, and numeric modes are separate structures. |
| Information Theory Auditor | pass | `SquareGrid<2,2>` is exactly eight bits; eight Squarebits are sixteen bits. |
| Computer Architecture Realist | pass | Logical adjacency does not imply physical placement; routing, conversion, and synchronization stay charged. |
| Device Physics Reviewer | defer | WP-SQ-004 owns whether state axes and grid neighbors correspond to physical placement or interconnect. |
| Experimental Methodologist | pass | Boundaries, schedules, controls, metrics, and first spatial experiments are preregistered. |
| Prior-Art & Novelty Auditor | defer | WP-SQ-002 must cover bitplanes, cellular arrays, systolic/wavefront machines, image processors, bitboards, and 2D memories. |
| Reliability Steward | pass | Edge policy, partial neighborhoods, update schedule, and aggregate failure boundaries are explicit. |
| Algorithm Researcher | pass | Search/sort remain linear controls while topology-sensitive workloads become primary. |
| ISA & Compiler Designer | pass | Linearization is explicit; row, column, Morton, and custom paths cannot be silently inserted. |
| Notation & Semantics Editor | finding closed | Local X/Y and spatial axes could collide; topology now uses `(row,column)` exclusively. |
| Benchmark Numeracy Checker | pass | Capacity uses `2WH`; plane traffic, directional transfer, serialization, and synchronization remain separate. |
| Research Integrity & Provenance | pass | The insight narrows existing work rather than retroactively promoting linear results. |
| Hardware Implementer | defer | WP-SQ-004 owns placement, neighbor wiring, tile boundaries, and peripheral cost. |
| Research Panel | pass | The specification opens a distinct topology question without claiming that a 2D drawing creates physical advantage. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| SQT-001 | major | `SquareWord<8>` could be mistaken for an eight-bit 2D byte. | Closed: it is sixteen bits; `SquareGrid<2,2>` is the eight-bit `SquareByte`. |
| SQT-002 | major | Linear carry along cell index was being treated as natural. | Closed: carry requires a typed row, column, serial, wavefront, carry-save, or residue mode. |
| SQT-003 | major | Search and sort risked leading the evidence while imposing total order. | Closed: they remain controls; spatial workloads lead the topology suite. |
| SQT-004 | major | Logical adjacency could be mistaken for cheap physical routing. | Closed: placement and routing remain WP-SQ-004 claims. |

## Fixed point

WP-SQ-012 is admitted. There are no unresolved critical or major findings.
Rust grid code remains held for a new work package. Prior-art and physical
claims remain deferred to WP-SQ-002 and WP-SQ-004.
