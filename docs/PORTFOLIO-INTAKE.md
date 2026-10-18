# MISER proposed dependency intake

Status: standalone scaffold; parent portfolio registration is planned, not integrated.

| Field | Proposal |
|---|---|
| Repository | giodl73-repo/MISER (private), main |
| Series/path | Tools & Infrastructure; repos/tools-infra/miser/ (proposed) |
| Type | experiment/tooling lab; future shared measurement dependency only if justified |
| Role | measured Rust space-efficiency guidance and executable evidence checks |
| Corpus | synthetic generator now; real consumer data remains consumer-owned |
| First validation | cargo test --locked |

No product-to-product runtime dependency. Safe Rust core is product-neutral. IceLines
is first planned consumer; RLINE/SLICE may supply a second case. Native allocator
measurement stays in the MISER binary rather than leaking into consumer libraries.

| System | Relationship | Status |
|---|---|---|
| ROLES | local review artifact convention | adopted locally; parent usage row pending |
| PITFALL | local principles/invariants/pitfalls | adopted locally; parent usage row pending |
| VTRACE | explicit experiment/test/review trace; full tool integration | planned |
| FERRIS | build/evidence adapter after schema stabilizes | planned |
| MAXIM / STACK-AND-TRACK | educational/impact methodology references | no runtime dependency |
| PROOF / MDPATH | future documentation validation if needed | deferred |
| FLETCH / MDCROP / MDPORT | corpus distribution/context indexing | out of foundation scope |
| RLINE / METIS-CORE / RPLAN / RCOUNT | shared math, partition and election kernels | no upstream runtime need |

Parent completion checklist (MISER-006): inspect TRACKER current instructions and dirty
state; classify canonical family in portfolio-taxonomy.json; add TRACKER.md and repo-map
entry; add submodule at the agreed legacy path; update relevant ROLES/PITFALL and
Rust-build/Pages usage records; commit child first, then parent pointer/intake changes.
Do not auto-pull unrelated submodules. Initial C:/src/MISER remains standalone until
this explicit portfolio pulse is executed. Public WASM exception is in CONTEXT.md.
