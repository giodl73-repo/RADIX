# Bond Order as a Counting Test

Status: working draft
Paper ID: ROOT-15
Claim stage: role-reviewed draft, not publication-ready

## Abstract

ROOT-14 introduced molecular orbitals as wave combinations. ROOT-15 asks what
that model can count.

In introductory molecular-orbital theory:

```text
bond order = (bonding electrons - antibonding electrons) / 2
```

The rule is not magic and not a complete energy calculation. It is a disciplined
bookkeeping test: if bonding and antibonding occupancy cancel, the model
predicts no net covalent bond from those orbitals. If bonding occupancy wins,
the molecule has net bonding character.

The payoff is oxygen. A molecular-orbital diagram can place two electrons in
separate antibonding pi orbitals, leaving them unpaired. That explains why `O2`
is paramagnetic at the introductory model level.

## 1. From Shape to Count

ROOT-14 used:

```text
bonding MO     ~ psi_A + psi_B
antibonding MO ~ psi_A - psi_B
```

That distinction becomes stronger when electrons occupy the orbitals. Electrons
in bonding orbitals add stabilizing density between nuclei. Electrons in
antibonding orbitals oppose that bonding contribution.

The counting rule is:

```text
BO = (N_bonding - N_antibonding) / 2
```

This is a model statistic. It summarizes an orbital diagram; it does not
replace measured bond length, dissociation energy, spectroscopy, or computed
wavefunctions.

## 2. The Clean First Pair: H2 and He2

Hydrogen is the simplest teaching case. Two hydrogen atoms contribute two
electrons. In the simple MO picture, both occupy the lower-energy bonding
orbital:

```text
H2: BO = (2 - 0) / 2 = 1
```

The model predicts a net bond.

Helium gives the cancellation case. Two helium atoms contribute four electrons.
The bonding orbital fills, then the antibonding orbital fills:

```text
He2: BO = (2 - 2) / 2 = 0
```

The ordinary introductory MO model therefore predicts no normal covalent `He2`
bond.

These two examples are important because they show that ROOT is not just
drawing beautiful lobes. The model can say no.

## 3. The Counting Table

For common introductory homonuclear diatomic examples, the valence-level count
can be summarized as:

![Bond order counting test](figures/bond-order-counting-test.svg)

| Molecule | Bonding electrons | Antibonding electrons | Bond order | Introductory MO result |
|---|---:|---:|---:|---|
| `H2` | 2 | 0 | 1 | stable, diamagnetic |
| `He2` | 2 | 2 | 0 | no normal covalent bond in the simple model |
| `N2` | 8 | 2 | 3 | strong bond, diamagnetic |
| `O2` | 8 | 4 | 2 | paramagnetic; two unpaired electrons |
| `F2` | 8 | 6 | 1 | single bond, diamagnetic |

The table is deliberately modest. It does not derive the full second-row MO
ordering. It uses source-backed introductory counts and leaves the detailed
sigma/pi ordering story for ROOT-16.

## 4. Oxygen as the Evidence Hook

Oxygen matters because its behavior is not just a number in a table. Molecular
oxygen is paramagnetic: it is attracted by a magnetic field because it has
unpaired electrons.

In the introductory MO account, the last two valence electrons of `O2` occupy
separate degenerate antibonding pi orbitals. The result is:

```text
O2: BO = (8 - 4) / 2 = 2
```

and two unpaired electrons.

That is the conceptual advance over a flat Lewis double-bond sketch. The MO
model does not merely say "double bond." It also explains why oxygen has
magnetic behavior.

## 5. What Bond Order Is Not

Bond order should not be promoted beyond its evidence class.

ROOT-15 may say:

```text
Within a specified MO diagram, bond order counts net bonding occupancy.
```

ROOT-15 should not say:

```text
Bond order exactly equals bond strength.
```

Bond order often correlates with bond length and bond energy inside related
families. But measured chemistry depends on nuclear charge, orbital energies,
electron repulsion, geometry, environment, and the approximation method used.

ROOT's rule is: count first, measure later.

## 6. Why This Belongs in ROOT

ROOT began with roots as diagonal lengths and zero constraints. The atomic
branch added roots of wavefunctions: angular nodes, radial nodes, and polynomial
zeros. Molecular orbitals add another kind of root discipline:

```text
occupancy creates a countable difference
```

The model has a visible geometry, but it also has an arithmetic test. Bonding
minus antibonding becomes a number that predicts whether the model expects a
bond at all.

This is a better kind of wonder. The diagram is not decoration. It is tied to a
count, and the count meets observable behavior.

## 7. What Comes Next

ROOT-15 opens three next moves:

- ROOT-16: sigma/pi ordering and oxygen paramagnetism in detail;
- ROOT-17: oxygen-family ions and the bond-order trend;
- ROOT-18: bond order versus measured bond length and bond energy.

## 8. Source Notes

ROOT-15 rests on:

- OpenStax Chemistry 2e for the MO bond-order rule and oxygen paramagnetism;
- LibreTexts for the oxygen paramagnetism case and related bond-order trends;
- MIT OCW for molecular-orbital and paramagnetism teaching materials.

Publication should add a more technical quantum chemistry source before
formalizing the second-row orbital ordering.

## 9. Review Notes

Must-fix before publication:

- add a source-gated second-row MO ordering derivation or keep it out;
- decide whether table counts should be valence-only or include a separate
  core-electron note;
- add measured bond length/energy only with source custody;
- keep magnetic behavior qualitative unless a physics source is added.
