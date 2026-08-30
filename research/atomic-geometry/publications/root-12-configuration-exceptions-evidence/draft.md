# Configuration Exceptions as Evidence

Status: working draft
Paper ID: ROOT-12
Claim stage: role-reviewed draft, not publication-ready

## Abstract

Electron-configuration exceptions are often taught as memorization traps:
chromium is "really" `[Ar] 3d^5 4s^1`, copper is "really"
`[Ar] 3d^10 4s^1`, and the student is told that half-filled and full-filled
subshells are stable.

ROOT-12 keeps the useful shorthand but changes the posture. Exceptions are not
embarrassments. They are evidence that filling rules are first-pass models,
while real many-electron atoms require reference data and deeper theory.

## 1. The First-Pass Rule

ROOT-11 framed Aufbau, Pauli exclusion, and Hund's rule as configuration rules.
The naive filling expectation for the first transition-row examples is:

```text
Cr predicted: [Ar] 4s^2 3d^4
Cu predicted: [Ar] 4s^2 3d^9
```

Those predictions follow a simple story: fill the lower listed subshell before
continuing to the next.

But real ground-state configurations are commonly listed as:

```text
Cr reference: [Ar] 3d^5 4s^1
Cu reference: [Ar] 3d^10 4s^1
```

![Configuration exception comparison](figures/configuration-exceptions.svg)

The lesson is not "rules are fake." The lesson is "rules have domains."

## 2. The Shorthand

The classroom explanation says that half-filled and filled `d` subshells gain
stability:

```text
Cr: d^5 is half-filled
Cu: d^10 is filled
```

That shorthand is useful. It points to real effects: exchange, electron
repulsion, subshell energy closeness, and many-electron structure.

But shorthand is not a derivation. ROOT should not let the phrase "extra
stability" become a magic incantation. The actual question is energetic:

```text
Which occupancy gives the lowest ground-state energy for the atom?
```

That question belongs to many-electron quantum mechanics and spectroscopy.

## 3. Notation Order Is Not Filling History

Configurations can be written with different ordering conventions:

```text
[Ar] 3d^5 4s^1
[Ar] 4s^1 3d^5
```

Both can describe the same chromium occupancy. They do not necessarily tell a
literal story about which electron "entered" first.

This matters because many explanations say an electron "jumps" from `4s` to
`3d`. ROOT may use that phrase only as a marked teaching metaphor. The safer
claim is:

```text
The ground-state occupancy differs from the naive filling prediction.
```

That sentence is boring and correct, which makes it a better base layer.

## 4. Evidence Layer

NIST and related references give ROOT a way to stop arguing by mnemonic.
For element-specific claims, ROOT should check:

- neutral atom or ion;
- ground state or excited state;
- configuration notation;
- term/level where relevant;
- source and date/access note.

ROOT-12 does not yet perform a full NIST Atomic Spectra Database workflow.
It sets the standard: chromium and copper claims are examples, not license to
invent configurations by pattern.

## 5. What This Teaches ROOT

The ROOT sequence now has a recurring structure:

```text
clean theorem -> useful model -> exception -> better source boundary
```

In geometry, the Pythagorean theorem gives exact square and cube diagonals. In
phi, a quadratic identity gives a clean fixed point but natural-form claims
need evidence. In atoms, SPDF and node rules are clean within hydrogen-like
models, but many-electron configurations require reference data.

The pattern is not a failure of rigor. It is rigor doing its job.

## 6. What Comes Next

ROOT-12 opens two next steps:

- ROOT-13: a worked NIST ASD lookup, starting with a simple element;
- ROOT-14: molecular orbitals as constructive and destructive wave
  combinations.

The NIST path deepens evidence. The molecular path deepens wave geometry.

## 7. Source Notes

ROOT-12 rests on:

- NIST atomic reference configurations and spectroscopy notation;
- NIST ASD as the evaluated-data endpoint;
- OpenStax for filling rules and exception framing;
- ROOT-07 through ROOT-11 for internal quantum-number and configuration
  foundations.

Publication should add direct query evidence for chromium and copper before
making this a final article.

## 8. Review Notes

Must-fix before publication:

- add direct NIST lookup notes for chromium and copper;
- add stronger source support for exchange and many-electron energetics;
- add a note on neutral atoms versus ions;
- decide whether ROOT-13 is a NIST workflow paper or a molecular-orbital
  bridge.
