# Shells, Configurations, and Spectral Evidence

Status: working draft
Paper ID: ROOT-11
Claim stage: role-reviewed draft, not publication-ready

## Abstract

ROOT-07 through ROOT-10 built orbital geometry from quantum numbers, angular
nodes, radial nodes, and Laguerre roots. ROOT-11 connects that geometry to the
notation chemists and spectroscopists use:

```text
1s^2 2s^2 2p^6 ...
```

The central boundary is simple. Electron configurations are not pictures of
electron paths. They are occupancy notation inside a model, checked and refined
against spectral evidence.

## 1. Four Words That Must Stay Separate

ROOT should not collapse shell, subshell, orbital, and electron.

| Word | Definition at this level | Example |
|---|---|---|
| shell | same principal quantum number `n` | `n = 2` |
| subshell | same `n` and `l` | `2p` |
| orbital | one orientation state within a subshell | one `2p` orientation |
| electron | occupied quantum state including spin | one electron in `2p` |

The difference matters because SPDF notation can refer to a shape family, a
subshell, a configuration entry, or an approximate chemistry drawing depending
on context.

![Configuration ladder](figures/configuration-ladder.svg)

## 2. Capacity From ROOT-07

ROOT-07 gave the orientation count:

```text
orientations = 2l + 1
```

Pauli exclusion adds the spin occupancy rule: each spatial orbital can hold two
electrons with opposite spin states. So:

```text
subshell capacity = 2(2l + 1)
```

The familiar capacities follow:

| Subshell | `l` | Orientations | Capacity |
|---|---:|---:|---:|
| `s` | 0 | 1 | 2 |
| `p` | 1 | 3 | 6 |
| `d` | 2 | 5 | 10 |
| `f` | 3 | 7 | 14 |

This is a good ROOT moment: the capacity pattern is not memorized decoration.
It is a consequence of angular states plus spin occupancy.

## 3. Configuration Notation

A configuration records occupancy:

```text
1s^2
```

means shell `n = 1`, subshell `s`, occupied by two electrons.

```text
2p^6
```

means shell `n = 2`, subshell `p`, occupied by six electrons.

This notation is compact, but it hides the ladder beneath it. `2p^6` compresses
shell, angular momentum family, three orientations, spin occupancy, and model
assumptions into four characters.

## 4. Filling Rules Are Rules, Not Geometry

Introductory chemistry uses three core rules:

- Aufbau principle: fill lower-energy orbitals first in the standard ordering.
- Pauli exclusion principle: no two electrons in an atom have the same full set
  of quantum numbers.
- Hund's rule: fill degenerate orbitals singly before pairing when possible.

These are practical and powerful. They are not the same thing as deriving
orbital shapes from spherical harmonics or radial functions.

ROOT should say:

```text
Filling rules predict many ground-state configurations and organize chemical
patterns.
```

ROOT should not say:

```text
The Aufbau diagram proves the shape of atoms.
```

Filling order is energy/model bookkeeping. Shape came earlier from wavefunction
geometry. Evidence comes from spectra.

## 5. Exceptions Are Not Embarrassments

Electron configuration exceptions are often taught as annoying memorization.
ROOT should treat them as evidence that simple rules are approximations.

Transition metals and ions can deviate from naive filling order because real
multi-electron atoms involve electron-electron interaction, shielding, exchange
effects, relativistic corrections, and small energy differences between
subshells.

That does not make Aufbau useless. It makes it a first-pass model.

## 6. Spectral Evidence

NIST gives ROOT the evidence layer. Its Atomic Spectra Database provides
critically evaluated data for atomic energy levels, wavelengths, and transition
probabilities. That is the right place to go before making element-specific
claims.

The hierarchy is:

```text
quantum numbers -> configuration notation -> filling model -> measured spectra
```

ROOT-11 does not perform a database lookup yet. It defines the standard:
future element papers should cite evaluated levels or transitions when the
claim depends on real atomic data.

## 7. What Comes Next

ROOT-11 opens two paths:

- electron-configuration exceptions as case studies;
- molecular orbitals as constructive and destructive wave combinations.

The first path is atomic and spectroscopic. The second path moves toward
chemistry and bonding.

## 8. Source Notes

ROOT-11 rests on:

- NIST for atomic states, shells, configurations, and evaluated spectral data;
- OpenStax Chemistry for filling rules, electron configurations, and exceptions;
- internal ROOT-07 through ROOT-10 for quantum-number and orbital-geometry
  foundations.

Publication should add a worked NIST ASD lookup before making any
element-specific claim.

## 9. Review Notes

Must-fix before publication:

- add a worked NIST example for one simple atom;
- add transition-metal exception examples only with source custody;
- add glossary entries for level, term, shell, subshell, orbital, and
  configuration;
- decide whether ROOT-12 should be configuration exceptions or molecular
  orbitals.
