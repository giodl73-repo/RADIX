# LLM Grouped Dot Specification Wave

Goal: test groupwise coefficient factoring against an equally optimized packed
two-bit bitplane control.

| Stage | Status | Decision | Next |
|---|---|---|---|
| Identity | review-complete | factor shared coefficient products | WP-SQ-052 |
| Baseline | review-complete | packed bitplane uses same factoring | exact parity |
| Interaction | review-complete | fourth `x AND y` sum | nonseparable control |
| Counts | review-complete | access and arithmetic remain separate | Rust trace |
| Performance | held | no coefficients or kernel timing | later sourced wave |

Review disposition: [ROLE-REVIEW.md](ROLE-REVIEW.md).
