# Pulse 08: borrowed access with cached actual report payloads

Question: can a lazy borrowed row handle preserve full typed data and indexed
query projections while avoiding the eager view's temporary footprint?
Falsification: field/JSON/query parity fails, or compact handles do not reduce
query scratch allocations on the same rows and access workload.

EXP-005 / MISER-010: compare current inline direct borrowing, EXP-004 sparse eager
views, and sparse lazy row handles. Keep all payload widths and missing bits.
Normalize cached realtime and time-on-ice inputs through pinned IceLines public
functions; pin byte hashes and assert their source context limitations. This is
partial actual rich-report coverage, not all report families or native loader parity.

Measure fresh-process alternating forward/reverse triplets on base and cached-report
first-eight rows. Include total constructed store allocations and complete sorted
query scratch, but separate native allocation from RSS/WASM/browser. Validate full
row/keyed/JSON parity and complete query projections before timing. Preserve all
samples and regressions. Production PlayerView migration remains a design gate;
no public API or consumer storage changes in this pulse.

Measured: evidence/EXP-005.md. Native lazy handle 16 bytes versus eager 112 and direct 8. Query scratch 205,584 versus eager 1,439,088 and direct 102,792 bytes. Cached-report private sparse store retained bytes fall 62.38%. Timings noisy; no speed conclusion. MISER-010 remains in progress for lifecycle and real consumer/native/WASM gates.
