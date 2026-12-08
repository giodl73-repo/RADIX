# Molecular Orbitals as Wave Combinations

Status: working draft
Paper ID: ROOT-14
Claim stage: role-reviewed draft, not publication-ready

## Abstract

ROOT-07 through ROOT-13 built atomic structure: SPDF labels, angular nodes,
radial nodes, Laguerre roots, configurations, exceptions, and evidence cards.
ROOT-14 crosses from atoms to molecules. The bridge is wave combination.

In molecular orbital theory, molecular orbitals can be approximated as linear
combinations of atomic orbitals. In the simplest schematic form:

```text
bonding MO     ~ psi_A + psi_B
antibonding MO ~ psi_A - psi_B
```

The plus combination increases electron density between nuclei. The minus
combination creates a node between nuclei. ROOT-14 treats this as model
geometry, not exact computation.

## 1. Why Molecules Need a New Step

Atomic orbitals are centered on one nucleus. Molecules have more than one
nucleus. A molecular electron is not simply assigned to one atomic container;
the molecular wavefunction can extend across the molecule.

The Linear Combination of Atomic Orbitals model, or LCAO, gives a first bridge:

```text
psi_MO = c_A psi_A + c_B psi_B
```

For an introductory symmetric case, ROOT can use:

```text
psi_A + psi_B
psi_A - psi_B
```

but it must remember what was omitted: normalization, overlap integrals,
different coefficients, molecular geometry, and many-electron effects.

## 2. Bonding Combination

When two compatible atomic wavefunctions combine in phase, the amplitudes
reinforce in the region between nuclei. In molecular orbital language, this is
a bonding combination.

```text
psi_bonding ~ psi_A + psi_B
```

The physically interpreted object is probability density, which depends on the
square magnitude of the wavefunction. The important middle term is the
interference term:

```text
(psi_A + psi_B)^2 = psi_A^2 + psi_B^2 + 2 psi_A psi_B
```

When the signs align between the nuclei, that cross term increases density in
the internuclear region.

![LCAO bonding and antibonding](figures/lcao-bonding-antibonding.svg)

## 3. Antibonding Combination

The out-of-phase combination is:

```text
psi_antibonding ~ psi_A - psi_B
```

Its square has the opposite cross term:

```text
(psi_A - psi_B)^2 = psi_A^2 + psi_B^2 - 2 psi_A psi_B
```

For the simple two-`1s` picture, this produces a node between nuclei. That
node matters: it removes electron density from the region that would otherwise
help hold the nuclei together.

This extends ROOT's node sequence:

```text
angular node -> radial node -> internuclear node
```

The node is not a wall and not a path. It is a zero in the molecular
wavefunction.

## 4. Bond Order as Bookkeeping

Introductory MO theory uses bond order:

```text
bond order = (bonding electrons - antibonding electrons) / 2
```

This is useful because it connects occupancy to expected bonding behavior. If
bonding and antibonding occupancy cancel, the model predicts no net bond from
that electron set.

But bond order is not a full bond-energy calculation. ROOT should keep it in
the model/bookkeeping layer unless a later paper brings in measured bond
lengths, dissociation energies, or computational results.

## 5. What This Explains and Does Not Explain

ROOT-14 may say:

```text
LCAO diagrams explain why combining atomic wavefunctions can produce bonding
and antibonding molecular orbitals.
```

ROOT-14 should not say:

```text
This diagram is the exact wavefunction of the molecule.
```

The first sentence is a model claim. The second sentence would require a
specific molecule, Hamiltonian, approximation method, basis set, and validation
standard.

## 6. Why This Belongs in ROOT

ROOT began with roots as lengths and zeros. Molecular orbital theory adds a
new pattern:

```text
form from combination
```

Two atomic wavefunctions can combine into lower- and higher-energy molecular
forms. Nodes appear or disappear depending on phase. The visible geometry is
again controlled by constraints, signs, and zero sets.

ROOT is now studying not just isolated roots, but how rooted structures combine.

## 7. What Comes Next

ROOT-14 opens several next papers:

- ROOT-15: bond order and simple diatomic molecules;
- ROOT-16: oxygen paramagnetism as an MO evidence case;
- ROOT-17: sigma and pi molecular orbitals;
- ROOT-18: hybrid orbitals as model language, not literal shapes.

## 8. Source Notes

ROOT-14 rests on:

- OpenStax Chemistry 2e for LCAO, constructive/destructive interference, and
  bond order;
- LibreTexts for bonding/antibonding definitions;
- MIT OCW for molecular-orbital lecture framing and probability-density
  expansion.

Publication should add a technical quantum chemistry source before deriving
LCAO variationally.

## 9. Review Notes

Must-fix before publication:

- add normalization/overlap caveat if formulas become more formal;
- decide whether the first worked molecule should be `H2` or `H2+`;
- add measured evidence only after choosing source standards;
- keep O2 paramagnetism for a later focused paper.
