# ROOT-09 Findings

## From: radial-node source sweep, 2026-08-30

F-01. ROOT-09 should keep the separated form from ROOT-08:
`psi(r, theta, phi) = R(r)Y_l^m(theta, phi)`. Radial nodes belong to `R(r)`.

F-02. The clean teaching formula is:

```text
radial nodes = n - l - 1
```

F-03. This formula can be framed as total nodes minus angular nodes:

```text
(n - 1) - l
```

F-04. Low-orbital examples are the best first explanation: `1s` has no radial
node, `2s` has one, `2p` has none, `3s` has two, `3p` has one, and `3d` has
none.

F-05. A radial node is a spherical zero surface in the hydrogen-like model.
It is not a wall, shell membrane, orbit path, or place where the electron
"bounces."

F-06. The associated Laguerre polynomial structure is the real deeper math, but
it should be deferred until the notation and source conventions are stable.

## Blocking Items

- B-01. Resolved for draft stage: add node-count formula and examples.
- B-02. Resolved for draft stage: add radial shell visualization.
- B-03. Deferred: associated Laguerre derivation.
- B-04. Deferred: many-electron corrections.

## Ready To Draft

ROOT-09 can be a strong ROOT paper because it moves from roots as radicals to
roots as zeros of functions in 3D quantum geometry.
