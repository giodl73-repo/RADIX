# Renderer ownership: measured inventory and next Rust question

EXP022 question: is an avoidable >=10MiB main package owner hidden behind
resident/active/recovery aliases? Two full diagnostic captures falsify that lead
for these named owners: first8 unique backing5,457,141B; after75 3,658,023B;
after imports3,912,464B; restart259,408B recovery only. Result/viewport arrays alias.
No JS owner rewrite selected. Confidence high in these explicit source-attested
identities, low in extrapolation to other owners or normal peak savings.

[Runtime.getHeapUsage](https://chromedevtools.github.io/devtools-protocol/tot/Runtime/#method-getHeapUsage)
provides separate JS used/allocated, embedder heap and backing-storage counters.
The installed Playwright protocol types document the same four fields. These are
not exact strong-owner retention, OS process totals or interchangeable with WASM
capacity. Instrumentation can change liveness; do not sum/subtract different fields
to assert a causal residual. Snapshots show large transient backing/embedder values
at8 and smaller values later without any app rewrite; no leak-free or precise
lifetime inference follows. See evidence/EXP-022.md and raw custody.

## Prototype question, unimplemented

BrowserEngine currently retains ActivePackage { package, repository, revision,
input_bytes } for both active and inactive resident seasons. Source SeasonPackage
is needed for full raw detail/export semantics; normalized repository enables
queries. Native EXP010's total12,678,257B first8 /8,784,976B final8 does not isolate
how much belongs to each. First measure that split on exact actual-engine states.

If dormant repository ownership is material, prototype dropping only inactive
normalized repositories while preserving all source packages and8 resident keys.
Reconstruct on selection, then measure active switching latency and transient peak.
Tradeoff: additional CPU/rebuild allocation vs retained repository bytes. Do not
assume first-load behavior can be changed, omit any season, reset LRU/input budget,
lose failed-selection rollback or narrow detail/export fields. Query borrowed views
must remain correct. Require actual native/WASM lifecycle parity, no-network resident
selection, repeatable storage gains and unchanged full original browser250MiB gate.
No candidate, saving, adoption or budget waiver is claimed by this design question.

Adopt: alias-aware measurement with separate metrics. Reject: removing recovery/
export bytes or retroactively reclassifying OS diagnostics as normal. Prototype:
native package/repository ownership split, with cold-rebuild option only if justified.
Target-unbound renderer identity and physical Android/private Linux gates remain.
