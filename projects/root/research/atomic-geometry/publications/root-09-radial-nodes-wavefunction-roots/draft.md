# Radial Nodes and Wavefunction Roots

Status: working draft
Paper ID: ROOT-09
Claim stage: role-reviewed draft, not publication-ready

## Abstract

ROOT-08 explained angular nodes. ROOT-09 turns inward: the radial factor also
has roots. In hydrogen-like orbitals, the wavefunction separates as:

```text
psi(r, theta, phi) = R(r)Y_l^m(theta, phi)
```

Angular nodes come from `Y_l^m`. Radial nodes come from `R(r)`. They are
spherical zero surfaces where the radial wavefunction vanishes. This makes
ROOT's atomic branch literal: roots are not only radicals or solutions; they
are places where a wavefunction is zero.

## 1. Three Node Counts

For hydrogen-like orbitals, the teaching formulas are:

```text
total nodes = n - 1
angular nodes = l
radial nodes = n - l - 1
```

The third formula is the first two subtracted:

```text
radial nodes = total nodes - angular nodes
radial nodes = (n - 1) - l
radial nodes = n - l - 1
```

This is a count, not a location formula. It says how many radial zero surfaces
exist. It does not tell us their exact radii.

## 2. Low-Orbital Examples

The first examples show the pattern cleanly:

| Orbital | `n` | `l` | Angular nodes | Radial nodes |
|---|---:|---:|---:|---:|
| `1s` | 1 | 0 | 0 | 0 |
| `2s` | 2 | 0 | 0 | 1 |
| `2p` | 2 | 1 | 1 | 0 |
| `3s` | 3 | 0 | 0 | 2 |
| `3p` | 3 | 1 | 1 | 1 |
| `3d` | 3 | 2 | 2 | 0 |

![Radial node count](figures/radial-node-count.svg)

The contrast between `2s` and `2p` matters. Both belong to shell `n = 2`, but
the `2s` orbital has one radial node while the `2p` orbital spends its one
node angularly. The total count is the same; the geometry is different.

## 3. What a Radial Node Is

A radial node is a radius where:

```text
R(r) = 0
```

Because `R(r)` depends only on distance from the nucleus, that zero becomes a
spherical surface in three dimensions.

This statement needs careful language. A radial node is not a shell wall. It is
not a track. It is not a membrane. It is a zero in the wavefunction. In the
simple hydrogen-like picture, probability density also vanishes there because
it is built from the square magnitude of the wavefunction.

ROOT should say:

```text
At a radial node, the hydrogen-like radial factor is zero.
```

ROOT should not say:

```text
The electron cannot cross this shell.
```

The second sentence smuggles in a particle-path picture that ROOT-07 already
rejected.

## 4. Radial Roots and Shell Depth

The formula `n - l - 1` shows why the first orbital of each angular family has
no radial nodes:

```text
1s: n = 1, l = 0 -> 0
2p: n = 2, l = 1 -> 0
3d: n = 3, l = 2 -> 0
4f: n = 4, l = 3 -> 0
```

Each family begins at `n = l + 1`. Extra shell depth beyond that minimum adds
radial nodes:

```text
2s -> 1 radial node
3s -> 2 radial nodes
4s -> 3 radial nodes
3p -> 1 radial node
4p -> 2 radial nodes
```

This is a good ROOT pattern: adding scale does not merely make the orbital
"bigger." It adds structured zeros.

## 5. Where the Deeper Math Lives

The exact hydrogen-like radial functions involve exponentials, powers of `r`,
and associated Laguerre polynomials. The radial nodes come from the polynomial
factor's roots after the physical constants and scaling are fixed.

ROOT-09 does not need to derive those functions yet. It only needs to name the
dependency honestly:

```text
radial-node count now;
radial-node locations later.
```

The next technical step is not a prettier picture. It is the radial equation:
why the allowed functions have the polynomial structure they do, and how their
roots determine node radii.

## 6. Hydrogen-Like Boundary

The clean formulas in this paper are hydrogen-like formulas. They apply to the
single-electron Coulomb problem and close relatives. Many-electron atoms add
electron-electron interaction, screening, effective potentials, and
approximation choices.

That does not make the formulas useless. It means ROOT must label the model.
Hydrogen-like orbitals are the grammar lesson. Many-electron orbitals are a
later dialect.

## 7. What Comes Next

ROOT-09 opens three next papers:

- ROOT-10: radial equation and associated Laguerre roots;
- ROOT-11: shells, subshells, electron configurations, and periodic table;
- ROOT-12: molecular orbitals as wave combinations.

The atomic branch now has a stable depth order:

```text
SPDF labels -> angular nodes -> radial nodes -> energy/configuration ->
molecular combination
```

## 8. Source Notes

ROOT-09 rests on:

- OpenStax hydrogen atom sections for quantum-number framing;
- LibreTexts radial-node material for `n - l - 1` examples;
- MIT OCW for radial equation context;
- NIST for notation.

Publication should add a rigorous derivation source before moving from node
counts to exact radial-node locations.

## 9. Review Notes

Must-fix before publication:

- add radial probability vs radial wavefunction distinction;
- add a specific `2s` radial-function example only after checking constants;
- add associated Laguerre notation in a technical appendix;
- decide whether ROOT-10 should be math-heavy or chemistry-facing.
