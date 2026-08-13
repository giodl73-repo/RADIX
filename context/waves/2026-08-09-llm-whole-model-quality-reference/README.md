# LLM whole-model quality reference wave

WP-SQ-058 implements the offline Rust whole-model evaluator for the frozen
SmolLM2/WikiText-2 quality-and-storage control.

- [Work package](WORK-PACKAGE.md)
- [Role review](ROLE-REVIEW.md)
- [Specification](../../../specs/LLM-WHOLE-MODEL-QUALITY.md)
- [Source record](../../../docs/LLM-QUALITY-SOURCE.md)
- [Result](../../../docs/LLM-WHOLE-MODEL-QUALITY-RESULT.md)

The accepted full-corpus result retains 302,956 paired target positions and
finds the additive format nondominated at group sizes 32 and 64. WP-SQ-058 is
admitted for K5 quality-and-storage evidence and makes additive eligible for a
separately specified K7 kernel bakeoff. The severe absolute two-bit quality
loss remains explicit; no runtime or hardware claim is admitted.
