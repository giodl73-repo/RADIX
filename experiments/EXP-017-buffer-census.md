# EXP017: main-context digest input buffer census

Hypothesis: explicit input clones in the current acquisition.digest contribute
material temporary ArrayBuffer bytes in the first8-window. Falsify a10MiB-scale
lead if cumulative input bytes after8 are below10MiB in either run; this threshold
selects investigation priority, not adoption or whole-browser acceptance.

Two fresh unchanged restored sparse-artifact full75 runs, original launch/1280x800/
Windows sampler, both905/332 imports,20 queries and restart. Copy current consumer
normal actions and assertions into a private diagnostic adapter. Observe calls to
main-context crypto.subtle.digest, recording byte length, caller tag and WeakRef
to the actual supplied ArrayBuffer. No buffers or payload views are strongly kept
by the observer. Record cumulative calls/bytes and not-yet-collected buffer counts
at catalog,1/8/9/75 packages, each import,queries,restart. Cap records1000 and reject
any dropped observations. Require the verified artifact digest helper still has
one explicit new Uint8Array(bytes).buffer clone per invocation, and record source hashes.

WeakRefs do not prove strong reachability, exact collection timing or leaks. Reading
them may delay collection until the current job ends. WebCrypto internal snapshots,
workers, service workers and other allocations are outside this observer. No forced
GC, tracing/dumps, launch flags, UI hiding or product edit. Wrapper/census metadata
add overhead; all OS observations are diagnostic, never normal250MiB acceptance.
Retain source, raw reports/samples, failures, original workload identity and both
runs. Do not sum cumulative allocation with retained bytes or equate it with RSS.

Source audit: activate retains main bytes and transfers a staging slice; wasm-bindgen
copies into linear memory and Rust validates/deserializes/builds the next owner
before eviction. Those copies support failure recovery or boundary isolation and
must not be removed casually. Catalog metadata uses a digest-keyed build index,
so ordinary known-package metadata reads do NOT parse full JSON on the main thread.

WebCrypto digest itself obtains an input-byte copy before async processing:
https://www.w3.org/TR/WebCryptoAPI/#SubtleCrypto-method-digest
Avoiding the extra JS clone may therefore be safe for regular ArrayBuffer views,
with explicit offset/length, SharedArrayBuffer fallback and mutation/transfer tests.
That is a future candidate, not an implemented saving or a waived input snapshot.
