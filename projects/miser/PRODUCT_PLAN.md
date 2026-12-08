# MISER product plan

Mission: teach and demonstrate efficient Rust ownership and representations with
reproducible measurements and preserved semantics, then prove real consumer gains.

Wave 1 establishes a tested lab and synthetic sparse-payload comparison. Wave 2
inventories IceLines ownership/layout and pins a real corpus. Wave 3 trials one
native/WASM representation at a time. Wave 4 reproduces a result in a second consumer
and publishes only the general guidance the evidence supports.

Non-goals for the foundation: migrating IceLines, waiving its 250 MiB browser limit,
a generic allocator framework, unsafe packed data structures, a new build platform,
a universal container recommendation, or public Pages deployment of private work.

First consumer: IceLines. Second consumer: select RLINE or SLICE based on measured
need. FERRIS, MAXIM, and portfolio trackers are explicit later integration targets.
Canonical task status and acceptance criteria: tracker.json / TRACKER.md. The current
wave is context/waves/2026-10-22-rust-structures/WAVE.md.
