# EXP028: renderer and GPU allocator child inventory

Question: do the existing two complete EXP016 diagnostic traces expose a repeated
named child allocator of at least10MiB at after8 or queries-settled, suitable for a
specific next ownership investigation? Enumerate renderer and snapshot-identified
GPU roots separately, rank child effective_size and size separately, retain their
ancestors, GUIDs and every byte attribute. A large provider is not automatically
an application owner or removable memory. No rewrite follows from size alone.

Replay the established strict EXP016 app/frame/worker/native request GUID/export-ID
checker against runs3/4 before analysis. Stream original traces with a new safe
Rust analyzer; select exact checkpoint native spans/export IDs/PIDs from that
qualified replay, require one process-local detailed block per role/checkpoint,
keep global namespace and graph counts separate, verify event counts. Match GPU
by the same checkpoint's process_types metadata, not a late role extrapolation.
Inspect all9 successful detailed checkpoints in each run, not failed attempts1/2.
Their failures remain prior evidence. Old raw custody hashes bind original bytes.

Predeclare lead screen: exact stable child path (no inferred address
canonicalization) >=10MiB effective_size at the same after8 or queries-settled
checkpoint in both recorded runs. Report size-only nodes separately; do not use
them to pass this effective-size screen. Ancestors/children/shared ownership may
overlap: no sums, physical/private/Rust residual or whole-browser savings claim.
Provider roots, global resources, soft/hard limits and absent values are not
interchangeable. A matching allocator is an investigation lead, not proof of an
IceLines-caused allocation or an available reduction.

Validate duplicate/missing/wrong ID/PID/spans/detail/units/overflow guards, require
both role/checkpoint matrices complete and preserve source, raw analyses and
negative inputs/results. Reuse old browser measurements; no new browser flags,
capture, application/CSS/data change, memory target revision, private hosted retry,
phone execution or publication. Native/WASM gains and original250MiB/500ms failures
stay separate. Review through six installed single-agent lenses.
