# Working in MISER

MISER studies measured Rust space efficiency. Read CONTEXT.md first, then
README.md, PRODUCT_PLAN.md, context/waves/PHASES.md, the active wave/pulse,
.roles/ROLE.md, tracker.json, and .pitfall/PITFALL.md before changing the lab.
Use the local miser-wave, miser-pulse, and miser-research skills under .claude/skills/.

- Keep source safe Rust; the binary-only System allocator forwarding module is
  the documented unsafe boundary. Explain and test any change to that boundary.
- Retain every semantic distinction. Never narrow data silently to win a benchmark.
- Label synthetic workloads. Native allocation bytes are not RSS, WASM linear
  memory, compressed size, or whole-browser memory.
- Preserve raw samples and negative outcomes. New runs use new output paths.
- Use experiment IDs and explicit acceptance evidence. Planned work stays planned.
- Keep credentials and private consumer datasets out of source and reports.
- Run cargo fmt --check, cargo clippy --all-targets --locked -- -D warnings,
  cargo test --all-targets --locked, and cargo run --locked -- check . for changes.
- After tracker.json edits run cargo run --locked -- tracker --write .
- Before committing use user.name=giodl73-repo and user.email=giodl73@gmail.com.

Do not modify consumer repos as part of an experiment unless that task explicitly
includes adoption. Do not add expensive CI matrices without a measured need.
