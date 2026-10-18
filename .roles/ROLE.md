# MISER review panel

This panel follows the [ROLES convention](https://github.com/giodl73-repo/ROLES).
Roles are review lenses, not claims of independent reviewers or delegated agents.

- [layout](parliament/layout.md): read before work affecting this lens.
- [measure](parliament/measure.md): read before work affecting this lens.
- [safety](parliament/safety.md): read before work affecting this lens.
- [consumer](stakeholders/consumer.md): read before work affecting this lens.
- [teach](editorial/teach.md): read before work affecting this lens.
- [keeper](stakeholders/keeper.md): read before work affecting this lens.

Representation or evidence changes require layout, measure, safety, and consumer
review. Guidance changes add teach; tracker/releases add keeper. The foundation
uses all six. Record findings under `signals/roles/check/`, evidence reviewed,
resolved items, and remaining conditions. Resolve P1/P2 before calling a release
ready. P3 notes may become tracked follow-up work. Review does not replace tests.
Durable rules live in `.pitfall/` and `design/`; task status lives in `tracker.json`.
