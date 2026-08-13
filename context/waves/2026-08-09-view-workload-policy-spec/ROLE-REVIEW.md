# WP-SQ-037 Role Review

Date: 2026-08-09

Artifacts reviewed: `specs/VIEW-WORKLOAD-POLICIES.md`,
`specs/BOUNDED-LAZY-VIEW.md`, and this wave record.

## Disposition

| Role | Result | Finding or rationale |
|---|---|---|
| Formal Algebra Steward | pass | Workload and replacement choices alter only redundant materialization; canonical state and observation semantics stay fixed. |
| Information Theory Auditor | pass | All candidates retain exactly `ID` information bits plus explicitly counted redundant slices. |
| Computer Architecture Realist | pass | Complete-slice capacity, cold start, policy metadata semantics, and unweighted events are explicit without hardware equivalence. |
| Device Physics Reviewer | defer | Tags, timestamps, comparators, ports, routing, area, energy, and device behavior remain absent. |
| Experimental Methodologist | pass | Scans, hot sets, mixed access, invalidation, phase shift, policy ties, and policy divergence provide discriminating controls. |
| Prior-Art & Novelty Auditor | pass | FIFO, LRU, scans, and working-set tests are conventional and carry no novelty claim. |
| Reliability Steward | pass | Every candidate remains subject to after-operation consistency and occupancy checks; invalid generators return no program. |
| Algorithm Researcher | pass | The complete candidate matrix answers a bounded locality question without prematurely choosing a policy. |
| ISA & Compiler Designer | defer | Abstract slice events do not establish instruction selection, lowering cost, or target cache behavior. |
| Notation & Semantics Editor | pass | Policy refresh, replacement eviction, write invalidation, hit, fill, and bypass remain distinct terms. |
| Benchmark Numeracy Checker | pass | Cycles, hot-set size, slice capacity, orientations, and full event vectors have explicit denominators. |
| Research Integrity & Provenance | pass | Cold synthetic families and retained ties prevent promotion to representative workload or universal-winner claims. |
| Fault & Security Boundary | defer | Timing leakage, adversarial access, races, crashes, and dirty recovery are outside this wave. |
| Library Maintainer | pass | The legacy API remains LRU; explicit policy selection can be additive and isolated. |
| Research Panel | pass | This is the necessary controlled bridge between cache mechanics and later evidence-based selection. |

## Finding ledger

| ID | Severity | Finding | Resolution |
|---|---|---|---|
| VWP-001 | major | Calling synthetic families representative could inflate external relevance. | Closed: they are declared controls; real-world frequency and performance remain unsupported. |
| VWP-002 | major | A scalar winner would silently weight unlike operations and storage. | Closed: every candidate retains the full vector; no score or universal rank is emitted. |
| VWP-003 | major | FIFO could be implemented as LRU if hits refresh its timestamp. | Closed: only FIFO insertion/allocation establishes its order; exact divergence fixtures are mandatory. |
| VWP-004 | major | Different policies might be compared on different state semantics. | Closed: every candidate must equal eager-dual observations and final state. |
| VWP-005 | major | Invalid workload parameters could produce partial or shape-dependent traces. | Closed: cycles and hot sets are prevalidated before program generation or execution. |
| VWP-006 | major | Eviction could again absorb invalidation events. | Closed: cause-specific counters and write-invalidation controls remain required under both policies. |
| VWP-007 | minor | Capacity-zero duplicate LRU/FIFO rows could be removed as noise. | Closed: duplicates are retained as policy-independence null controls. |

## Fixed point

WP-SQ-037 is admitted. There are no unresolved critical or major findings.
WP-SQ-038 may implement the additive policy API, workload generators, complete
candidate matrix, and exact controls. Automatic selection, weighted ranking,
runtime, physical, atomicity, crash, security, reduced-defect, and novelty
claims remain held.
