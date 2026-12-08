# Laguerre Roots and Radial Shape

Status: working draft
Paper ID: ROOT-10
Claim stage: role-reviewed draft, not publication-ready

## Abstract

ROOT-09 counted radial nodes. ROOT-10 asks where they come from. In
hydrogen-like orbitals, the radial factor is not an arbitrary curve. It has a
structured form: normalization, scale behavior, exponential decay, and a
polynomial factor. The finite radial nodes come from the positive roots of
that polynomial factor.

This paper is the first atomic paper where ROOT's name becomes literal in a
new way:

```text
radical root -> equation solution -> wavefunction zero -> polynomial root
```

## 1. The Factor View

ROOT-08 and ROOT-09 used the separated form:

```text
psi(r, theta, phi) = R(r)Y_l^m(theta, phi)
```

ROOT-10 looks inside `R(r)`. In a hydrogen-like solution, the radial function
can be understood as a product of factors:

```text
R_nl(r) = normalization x scale/power x exponential decay x polynomial factor
```

The exact symbols depend on the chosen scaled radius convention. For this
draft, the factor roles matter more than the final normalized formula.

![Radial function factor map](figures/radial-factor-map.svg)

## 2. Which Factor Makes the Nodes?

Normalization changes amplitude. It does not move zeroes.

The exponential decay controls the tail and helps make the function
normalizable. It does not create finite positive zeroes.

The scale/power factor controls behavior near the origin and carries angular
momentum dependence.

The associated Laguerre polynomial factor controls the finite radial roots.
Those roots become radial nodes:

```text
R_nl(r) = 0
```

at positive radii.

This is the conceptual bridge from ROOT-09's count to actual node locations.
The count says how many. The polynomial tells where, once a convention and
normalization are chosen.

## 3. The Count Returns

ROOT-09 used:

```text
radial nodes = n - l - 1
```

In the radial-function view, this count is the degree of the relevant
node-producing polynomial factor. That is why the first member of each angular
family has no radial node:

```text
1s: n - l - 1 = 1 - 0 - 1 = 0
2p: n - l - 1 = 2 - 1 - 1 = 0
3d: n - l - 1 = 3 - 2 - 1 = 0
4f: n - l - 1 = 4 - 3 - 1 = 0
```

Extra shell depth increases the polynomial degree:

```text
2s: 1 radial root
3s: 2 radial roots
3p: 1 radial root
4p: 2 radial roots
```

ROOT's language should be precise: these are radial roots of the wavefunction
factor, not physical shells.

## 4. A Low Example: `2s`

The `2s` orbital is the first good example because:

```text
n = 2
l = 0
radial nodes = 2 - 0 - 1 = 1
```

In common proportional forms, the `2s` radial function includes a linear
factor. A linear factor has one root, so the `2s` radial function has one
radial node.

This draft deliberately avoids pinning the exact radius until ROOT chooses a
single convention for Bohr-radius scaling and normalization. The stronger
publication version should show:

```text
proportional 2s form -> solve linear factor = 0 -> node radius
```

with the constants checked against one source convention.

## 5. Radial Wavefunction vs Radial Probability

ROOT must keep another boundary visible. A radial wavefunction `R(r)` and a
radial probability distribution are related but not identical. In spherical
coordinates, probability over shells includes volume weighting.

That means:

- zeroes of `R(r)` are also zeroes of probability density in the simple model;
- peaks of `R(r)` are not automatically peaks of radial probability;
- a radial probability plot may look different from the radial wavefunction.

Publication should add a figure for this distinction before using probability
plots.

## 6. Why This Belongs in ROOT

ROOT began with `sqrt(2)` as the diagonal of a square. That was a root as a
length. ROOT-03 made `sqrt(5)` the root inside a self-referential proportion.
ROOT-09 and ROOT-10 make root mean zero of a constrained function.

The conceptual line is:

```text
geometry asks for a length;
algebra asks for a solution;
wave mechanics asks for allowed functions;
nodes mark the roots of those functions.
```

This is the atomic branch's contribution. It does not abandon the original
root thesis. It enlarges it.

## 7. Hydrogen-Like Boundary

The clean Laguerre structure belongs to the hydrogen-like problem. Real atoms
with many electrons require additional approximations. Chemistry orbital
drawings can still use the vocabulary, but ROOT must not transfer exact
single-electron formulas into many-electron systems without source support.

ROOT-10 may say:

```text
In the hydrogen-like model, radial nodes come from roots of the radial
polynomial factor.
```

ROOT-10 should not say:

```text
Every atomic orbital has exactly this Laguerre polynomial form.
```

## 8. What Comes Next

ROOT-10 points to two paths:

- a technical appendix deriving the radial equation and associated Laguerre
  polynomial form;
- ROOT-11 on shells, subshells, electron configuration, and spectroscopy
  evidence.

The first path is mathematical. The second path is chemical and empirical.
They should not be merged too early.

## 9. Source Notes

ROOT-10 rests on:

- LibreTexts hydrogen radial-function and radial-node pages;
- MIT OCW quantum mechanics lecture notes;
- Dunkl's Laguerre/hydrogen math-physics note;
- OpenStax hydrogen atom framing.

Publication should choose one notation convention for scaled radius before
including exact formulas.

## 10. Review Notes

Must-fix before publication:

- choose one radial-function notation convention;
- add exact `2s` formula and node radius with checked constants;
- add radial probability distinction figure;
- decide whether associated Laguerre theory belongs in an appendix.
