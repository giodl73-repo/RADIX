# LLM Quantization Specification Wave

Goal: determine where a four-state, two-axis cell is semantically relevant to
LLMs before implementing a quantization emulator.

| Stage | Status | Decision | Next |
|---|---|---|---|
| Capacity | review-complete | Squarebit is two bits / four states | forbid 4-bit conflation |
| Primary use | review-complete | four-entry weight index | WP-SQ-050 |
| Native hypothesis | review-complete | separable additive decode | exact bakeoff |
| Controls | review-complete | LUT, interaction, packed INT2 | Rust reference |
| LLM quality | held | no real tensor or perplexity corpus | later sourced wave |

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
