# Oxygen Family as Magnetic Evidence

Status: working draft
Paper ID: ROOT-16
Claim stage: source-gated draft, not publication-ready

## Abstract

ROOT-15 introduced bond order as a counting test. ROOT-16 sharpens the test
with oxygen.

The useful move is not only saying that `O2` is paramagnetic. The deeper move
is to compare the oxygen family:

```text
O2+   O2   O2-   O2^2-
```

In the introductory molecular-orbital model, the changing electrons enter or
leave antibonding pi-star orbitals. That one occupancy zone controls two
visible outputs:

- bond order steps by one-half;
- the predicted magnetic state changes with unpaired electrons.

This is still a teaching model, not a full quantum-chemistry computation. But
it is a good ROOT object: 3D orbital structure becomes a count, and the count
meets an observable distinction.

## 1. The Occupancy Slot

ROOT-07 through ROOT-10 moved from `s/p/d/f` labels into angular and radial
node structure. ROOT-14 then combined atomic orbitals into molecular orbitals.
For oxygen, the relevant top of the valence diagram contains two degenerate
antibonding pi orbitals:

```text
pi*2p_x     pi*2p_y
```

Degenerate means the two slots have the same energy in the simplified diagram.
Hund-style filling leaves electrons unpaired before pairing them.

The key point is modest: ROOT is not drawing electron tracks. It is tracking
allowed occupancy states in a source-backed molecular-orbital diagram.

## 2. The Oxygen Family Count

![Oxygen family MO count](figures/oxygen-family-mo-count.svg)

| Species | pi-star occupancy | Total antibonding count | Bond order | Unpaired electrons | Introductory magnetic prediction |
|---|---|---:|---:|---:|---|
| `O2+` | 1 electron in `pi*` | 3 | 2.5 | 1 | paramagnetic |
| `O2` | 2 electrons in `pi*` | 4 | 2 | 2 | paramagnetic |
| `O2-` | 3 electrons in `pi*` | 5 | 1.5 | 1 | paramagnetic |
| `O2^2-` | 4 electrons in `pi*` | 6 | 1 | 0 | diamagnetic |

The arithmetic follows ROOT-15:

```text
bond order = (bonding electrons - antibonding electrons) / 2
```

For this family, changing the charge changes pi-star occupancy on top of the
filled lower antibonding sigma-star baseline. Removing one electron from
neutral oxygen raises the bond order to `2.5`. Adding one electron lowers it to
`1.5`. Adding two lowers it to `1`.

The magnetic prediction is separate from that number. It asks whether electrons
are paired. `O2+`, `O2`, and `O2-` leave at least one unpaired electron in the
introductory diagram. `O2^2-` pairs the pi-star electrons and is predicted
diamagnetic.

## 3. Why This Is Deeper Than SPDF Naming

`s/p/d/f` can become vocabulary trivia if ROOT stops at shape labels. The
oxygen family prevents that.

The path is:

```text
p orbitals -> pi molecular orbitals -> antibonding occupancy -> count -> magnetic prediction
```

That sequence is why atomic geometry belongs in ROOT. A visual structure does
not stay decorative. It becomes a disciplined counting system with a qualitative
test.

## 4. What Is Still Out of Scope

ROOT-16 does not yet claim:

- measured magnetic susceptibility;
- measured bond length;
- measured bond dissociation energy;
- full second-row orbital-energy derivation;
- quantitative computational chemistry.

Those belong in later notes with stronger technical source custody.

## 5. Source Notes

ROOT-16 rests on the same introductory source cluster as ROOT-15: OpenStax
Chemistry 2e, LibreTexts molecular-orbital material, and MIT OCW teaching
material on paramagnetism.

Before publication, ROOT should add a technical quantum-chemistry source and
decide whether the ion-family trend should be presented as a source-cited
teaching model or promoted into a fuller evidence table.

## 6. Review Notes

Must-fix before publication:

- add a technical source for the oxygen-family ion sequence;
- state whether the table is valence-only or includes hidden core
  cancellation;
- keep every magnetic claim qualitative unless measured data are added;
- avoid visual language that turns orbital occupancy into electron paths.
