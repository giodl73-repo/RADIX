# SPDF: Orbitals as 3D Probability Geometry

Status: working draft
Paper ID: ROOT-07
Claim stage: role-reviewed draft, not publication-ready

## Abstract

ROOT began with square roots, diagonals, phi, and spirals. Atomic structure
opens a different root path: constrained wave equations, eigenvalues, and
three-dimensional probability geometry.

The first rule is negative: an orbital is not a little track around a nucleus.
The useful picture is a probability-density surface shaped by quantum numbers.
The letters `s p d f` name orbital families tied to angular momentum:

```text
s -> l = 0
p -> l = 1
d -> l = 2
f -> l = 3
```

ROOT-07 is the first atlas entry for those forms.

## 1. The Vocabulary

Atomic states are described by quantum numbers. For this paper, the main ones
are:

| Symbol | Name | ROOT use |
|---|---|---|
| `n` | principal quantum number | shell/scale level |
| `l` | orbital angular momentum quantum number | subshell or shape family |
| `m_l` | magnetic quantum number | orientation within a shape family |
| `m_s` | spin quantum number | spin state, deferred here |

The orbital letters are historical spectroscopy notation, but they map cleanly
onto `l` values in modern quantum mechanics:

| Letter | `l` | Orientations `2l + 1` | Shape cue |
|---|---:|---:|---|
| `s` | 0 | 1 | spherical |
| `p` | 1 | 3 | two-lobed |
| `d` | 2 | 5 | four-lobed or related forms |
| `f` | 3 | 7 | more complex lobed forms |

![SPDF angular momentum map](figures/spdf-angular-map.svg)

The table should not be overread. It is a map of quantum-number families, not
a complete account of every electron in every atom.

## 2. What "3D Structure" Means Here

An orbital drawing is usually a surface enclosing a region where an electron is
likely to be found, according to a wavefunction. That surface is a
visualization convention. It is not a hard boundary, a shell wall, or a path.

ROOT should therefore ask four questions of every orbital image:

- Is this a hydrogen-like orbital or a many-electron approximation?
- Is the image showing wavefunction sign, probability density, or both?
- What probability or amplitude isosurface was chosen?
- Is this a real orbital combination or a complex spherical harmonic basis?

Those questions prevent a common mistake: treating a useful diagram as a
literal object.

## 3. Why Shapes Come From `l`

The angular part of hydrogen-like atomic orbitals is described by spherical
harmonics. The quantum number `l` controls angular complexity.

At the sketch level:

```text
l = 0: no angular node
l = 1: one angular node
l = 2: two angular nodes
l = 3: three angular nodes
```

That is why `s` orbitals are spherical in the angular part, while `p`, `d`,
and `f` orbitals acquire lobes and nodal planes or cones.

This is where ROOT connects atomic structure back to its root thesis. The
shape is not guessed. It is selected by solving a constrained equation under
boundary and normalization rules. The allowed states are disciplined forms,
not artistic inventions.

## 4. Radial Structure Is Separate

The same `l` family can appear at different shell levels `n`. Higher `n` can
add radial nodes. That means two orbitals can share an angular family while
having different radial structure.

For example:

```text
2p and 3p share l = 1 angular structure.
3p has additional radial structure compared with 2p.
```

ROOT-07 only opens this door. A later paper should separate angular nodes,
radial nodes, and full hydrogen radial functions.

## 5. Why SPDF Is Not Enough

The SPDF letters are useful, but they are not the full atom. Chemistry adds
electron configuration, many-electron interactions, shielding, effective
nuclear charge, orbital energy ordering, and spectroscopy.

ROOT-07 may say:

```text
The `p` subshell has three orbital orientations because `m_l = -1, 0, 1`.
```

ROOT-07 should not jump from that to:

```text
This is the exact shape of every p electron in every atom.
```

The first is a quantum-number claim. The second collapses visualization,
approximation, and many-electron physics.

## 6. The Source Boundary

Atomic geometry needs a stricter ladder:

| Layer | Claim type | Example |
|---|---|---|
| notation | source claim | NIST notation for atomic states and configurations |
| quantum model | theorem/model | solutions of Schrödinger-style equations |
| visualization | convention | chosen probability-density isosurface |
| spectroscopy | evaluated data | measured energy levels or transitions |
| chemistry | applied model | electron configurations and bonding behavior |

ROOT-07 stays mostly in notation, quantum model, and visualization convention.
It uses spectroscopy sources as authority for notation, not yet as a data
analysis target.

## 7. What Comes Next

The atomic branch can grow in several directions:

- ROOT-08 could derive angular nodes and spherical harmonics for `s`, `p`, and
  `d`.
- ROOT-09 could separate radial roots and shell nodes.
- ROOT-10 could connect electron configurations to the periodic table.
- ROOT-11 could explore molecular orbitals as wave combinations.
- A later app could render orbitals interactively after the math/source layer
  is stable.

## 8. Review Notes

Must-fix before publication:

- add a rigorous quantum-mechanics source for spherical harmonics;
- decide how much hydrogen wavefunction math belongs in the body;
- add a real/complex orbital convention note;
- add an optional glossary for shell, subshell, orbital, node, and isosurface.
