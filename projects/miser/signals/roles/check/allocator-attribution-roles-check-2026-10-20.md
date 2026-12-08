---
skill: roles-check
topic: allocator-attribution
date: 2026-10-20
roles_used: [layout, measure, safety, consumer, teach, keeper]
p1_count: 0
verdict: APPROVED-WITH-CONDITIONS
---
# Allocator diagnostic and typed-ID review

Single-agent lenses. Scope: faithful provider capture/analysis, not product or
resource acceptance. Reviewed producered76559, both raw traces/reports/OS samples,
all ten detailed responses, native dump spans/phase clocks, Rust helpers/tests,
provider units/roots/ownership edges and unchanged artifact023138e8.

| Role | Finding | Severity/disposition | Evidence/remedy |
|---|---|---|---|
| layout | Root and child metrics overlap | P2 resolved | Separate roots/V8 domains; no summation or OS-byte equation |
| layout | Streams still retain compact roots and one event payload | P3 explicit | Two passes and selected records, not constant-space/zero-allocation claims |
| layout | Provider bytes are not Rust row-layout measurements | P3 explicit | No mapping of V8 root to all WASM/native engine memory |
| measure | CDP GUIDs differ from exported dump IDs | P2 resolved | Native begin/end bridge; distinct RequestGuid/ExportId types |
| measure | Tracing/dumps alter costs and may coincide with collection | P3 retained | Diagnostic only; EXP013 normal failures remain authoritative |
| measure | Phase/GUID/PID ambiguity could select a wrong snapshot | P2 resolved | Unique original GUID/span/export group/app PID plus phase-clock bounds |
| safety | Byte scalars are hexadecimal and units matter | P2 resolved | Checkedu64 decode; object-unit values stay raw; malformed bytes reject |
| safety | Metadata thread sentinel is signed | P3 verified | tid:-1 accepted for metadata, checked worker conversion retained |
| safety | Deterministic dump mode can force GC | P3 verified | All ten explicit requests false; true/failed requests reject; no claim that natural GC is absent |
| consumer | Startup/one-season data cannot prove full-workload success | P3 explicit | No normal250MiB, phone or adoption claim |
| consumer | Observed compositor growth is not a proven leak | P3 explicit | UI/detail/scroll/time confounders retained; full workload next |
| consumer | Product code and worker policy must stay unchanged | P3 verified | Only private diagnostic flag/tooling; no launch/block/hide/new worker attachment |
| teach | Generic malloc attribution does not identify an application callsite | P3 explicit | Values labeled provider effective_size, no specific CSS/Rust cause |
| teach | Analysis changes need prior evidence compatibility | P3 verified | EXP014 replay exact equality |
| teach | Identity namespace error needs an executable guard | P3 verified | Tests prove request0x3 links export0x0 and ambiguity rejects |
| keeper | Raw/provider/ownership evidence must remain | P3 verified |14 exact raw/source archives and full traces preserved |
| keeper | Tests must run in ordinary validation | P3 verified |16 all-target passes; strict Clippy/format/check required |
| keeper | External validation gates remain open | P3 retained | Android deferred; private hosted Linux unverified after billing rejection |

Three amendments: bridge identity namespaces without numeric equality; retain
units/ownership and forbid scope-changing sums; separate diagnostic success from
normal resource acceptance and retain legacy replay. Four P2 findings resolved
for evidence/tool scope. No P1 in that scope; full-workload compositor/native
lifetimes are next. No product optimization or whole-goal completion asserted.
