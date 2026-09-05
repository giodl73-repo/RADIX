# Prime Root Source Hardening

Status: source-hardened for private publication-facing use
Owner: ROOT-76

## Decision

ROOT-76 source-hardens the prime-root rectangle theorem packet.

ROOT-74 proved internally that, for prime `p`:

```text
sqrt(p) is an integer-rectangle diagonal iff p = 2 or p == 1 mod 4
```

ROOT-76 attaches stable source custody to the theorem chain. The packet is now
source-hardened for private publication-facing use, while final public release
remains gated.

## What Was Hardened

The theorem chain has five source-backed layers:

| Layer | ROOT use | Source outcome |
|---|---|---|
| Rectangle condition | `sqrt(p)` diagonal iff `p = a^2 + b^2` | elementary Pythagorean reduction; no remaining source blocker |
| Mod-4 obstruction | odd `p == 3 mod 4` cannot be a sum of two squares | checked in Conrad's Gaussian integers notes |
| Gaussian machinery | norm, divisibility, division algorithm, Bezout, UFD | checked in Conrad's Gaussian integers notes |
| Modular bridge | Wilson and `x^2 == -1 mod p` for `p == 1 mod 4` | checked in Conrad's Wilson/modular note, bibliographic Wilson chapter located |
| Classification | `p = 2` or `p == 1 mod 4` iff `p = a^2 + b^2` | checked in Conrad and cross-checked against MIT OCW |

## Main Source Result

Keith Conrad's Gaussian integers notes give a compact route matching ROOT's
proof architecture:

```text
p = 2 or p == 1 mod 4
<-> x^2 == -1 mod p has a solution
<-> p = a^2 + b^2
```

This aligns directly with ROOT-31 through ROOT-32.

## Independent Cross-Check

MIT OCW Lecture 14 independently confirms the Gaussian-prime framing:

- `Z[i]` is used as the factorization setting;
- primes `p == 1 mod 4` split as conjugate Gaussian primes;
- primes `p == 3 mod 4` remain prime in `Z[i]`;
- the sum-of-squares corollary follows from this factorization behavior.

## Updated Publication Posture

Before ROOT-76:

```text
private proof-complete; source hardening needed
```

After ROOT-76:

```text
private proof-complete; source-hardened; final public release still gated
```

The remaining gates are editorial and portfolio-level, not theorem-discovery
gates:

- proof-polish review of the ROOT exposition;
- final citation style;
- licensing and rights review for any quoted or adapted material;
- portfolio approval before public visibility or publication.

## Boundary

This source-hardening pass adds no symbolic, mystical, biological, medical,
fertility, pregnancy, embryology, or developmental claim.
