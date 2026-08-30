# Spherical Harmonics and Angular Nodes

Status: working draft
Paper ID: ROOT-08
Claim stage: role-reviewed draft, not publication-ready

## Abstract

ROOT-07 named the SPDF families. ROOT-08 explains why those families have
shape. In the hydrogen-like model, the wavefunction separates into a radial
factor and an angular factor:

```text
psi(r, theta, phi) = R(r) Y_l^m(theta, phi)
```

The angular factor is a spherical harmonic. The quantum number `l` controls
angular complexity; `m_l` indexes states within that angular family. The
visible lobes in orbital drawings are not electron tracks. They are schematic
surfaces shaped by zeros, signs, and probability density.

## 1. Separation First

Atomic orbital pictures become misleading when they start with lobes. ROOT
starts with separation:

```text
wavefunction = radial part * angular part
```

or:

```text
psi(r, theta, phi) = R(r) Y_l^m(theta, phi)
```

`R(r)` handles distance from the nucleus. `Y_l^m(theta, phi)` handles angular
structure. ROOT-08 studies the angular side only.

This boundary matters. A lobe shape can change when radial nodes are included,
when a different isosurface is chosen, or when real combinations replace
complex basis functions. The angular story is necessary, but not the full
orbital.

## 2. Angular Nodes

A node is a place where the wavefunction is zero. An angular node is a nodal
surface caused by the angular part of the wavefunction.

At the atlas level:

```text
l = 0 -> 0 angular nodes
l = 1 -> 1 angular node
l = 2 -> 2 angular nodes
l = 3 -> 3 angular nodes
```

That is the cleanest way to deepen `s p d f`:

| Family | `l` | Angular nodes | Shape cue |
|---|---:|---:|---|
| `s` | 0 | 0 | angularly spherical |
| `p` | 1 | 1 | two lobes separated by a node |
| `d` | 2 | 2 | four-lobed or related nodal forms |
| `f` | 3 | 3 | more complex nodal forms |

![Angular node map](figures/angular-node-map.svg)

The node count is not the same as lobe count. Lobes are visible regions in a
chosen drawing. Nodes are zero sets of the wavefunction.

## 3. What `m_l` Does

For each `l`, the magnetic quantum number has values:

```text
m_l = -l, ..., 0, ..., +l
```

So there are:

```text
2l + 1
```

states in the angular family.

This explains why ROOT-07 listed:

```text
s: 1
p: 3
d: 5
f: 7
```

But there is a convention trap. The mathematical spherical harmonics are often
complex functions. Chemistry drawings such as `p_x`, `p_y`, and `p_z` are
real combinations chosen because they align with familiar axes. Both bases can
span the same angular space, but they are not the same picture.

ROOT should therefore say "orientation/basis" carefully. `m_l` labels angular
momentum projection in a chosen axis convention. A textbook orbital drawing is
usually a real visualization built from that space.

## 4. Probability, Sign, and Surface

An orbital drawing can encode multiple things:

- wavefunction sign or phase;
- probability density;
- an isosurface threshold;
- a cross-section;
- a real basis convention.

If a figure does not say which one it shows, ROOT should treat it as
schematic. This is not a failure of visualization. It is source custody.

For publication, ROOT should avoid saying:

```text
This is what the electron looks like.
```

Use:

```text
This is a schematic probability-density surface for a chosen orbital model.
```

## 5. Where Roots Re-Enter

ROOT is not leaving roots behind. In wave mechanics, allowed states come from
equations constrained by boundary conditions and normalization. Nodes are roots
of wavefunctions: places where the value crosses or reaches zero.

This gives the atomic branch its ROOT identity:

```text
root as radical -> root as solution -> root as zero of a wavefunction
```

The same word becomes richer. A square root solves a length problem. A nodal
root marks a zero surface in a quantum state.

## 6. What ROOT-08 Does Not Do

ROOT-08 does not derive the full hydrogen atom. It does not compute radial
functions. It does not explain electron filling order. It does not treat
many-electron atoms as exact hydrogen orbitals.

Those are later papers:

- ROOT-09: radial nodes and roots of radial wavefunctions;
- ROOT-10: shells, subshells, and spectroscopy evidence;
- ROOT-11: electron configuration and periodic-table patterns;
- ROOT-12: molecular orbitals as wave combinations.

## 7. Source Notes

ROOT-08 rests on:

- MIT OCW for spherical harmonics, angular momentum, and radial equation
  lecture context;
- OpenStax for hydrogen atom and probability framing;
- LibreTexts for separated wavefunction language;
- NIST for quantum-number notation.

Publication should add a stronger real-spherical-harmonics source before
making exact claims about chemistry-style orbital drawings.

## 8. Review Notes

Must-fix before publication:

- add a real-vs-complex basis section with source support;
- add a radial-node handoff note with formula only after sourcing;
- decide whether angular-node sketches need mathematical labels;
- add glossary entries for wavefunction, probability density, node, and
  isosurface.
