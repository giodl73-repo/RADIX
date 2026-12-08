# ROOT-55 Draft: Negative Pell Source Notes

## 1. The Question

ROOT has built a negative Pell sequence from examples to table checking and
proof-route scaffolding. The next problem is not another example. It is source
custody.

The theorem target is:

```text
x^2 - D y^2 = -1 has integer solutions exactly when
the simple continued fraction for sqrt(D) has odd period.
```

That sentence is fragile without a convention note, because sources do not all
count the continued-fraction period in the same displayed way.

## 2. ROOT's Convention

ROOT writes the square-root continued fraction as:

```text
sqrt(D) = [a0; overline(a1, ..., a_(L-1), 2a0)]
```

Here `L` counts the whole repeating block, including the closing `2a0` term.
With that convention:

```text
L odd  -> negative Pell has a seed solution
L even -> negative Pell has no integer solution
```

## 3. What The Sources Currently Do

MathWorld is useful for continued-fraction recurrence and norm identities. It
also gives a negative-Pell parity criterion, but its indexing convention differs
from ROOT's. MathWorld's displayed `r` counts the sequence before the final
`2a0`; ROOT's `L` includes that final term. This is why MathWorld's `r even`
criterion must be carried into ROOT as `L odd`.

Ikenaga's notes give the most direct checked theorem orientation for this
packet: even period prevents negative Pell, and odd period produces negative
Pell solutions at the appropriate convergents.

Chiang et al. 2018 gives modern peer-reviewed context. Its abstract confirms
that criteria for negative Pell solvability have been established through
simple continued-fraction period length, while the paper itself pursues a
separate construction and infinite descent path.

Lenstra's AMS Notices article remains a strong general Pell reference. ROOT-55
does not treat it as the precise source for the negative-Pell parity theorem
until the exact passage is checked.

## 4. What This Changes

ROOT-55 upgrades the sequence in one important way: the theorem is no longer
just internally scaffolded and source-gated. It now has a source-custody map.

That map says:

```text
formula identities -> MathWorld, cross-checked with caution
period-parity theorem orientation -> Ikenaga
modern negative-Pell context -> Chiang 2018
general Pell context -> Lenstra 2002
indexing translation -> required before citation
publication proof -> still gated
```

## 5. What Remains

The next publication-grade move is either:

1. write a proof appendix using complete quotients, with each lemma explicitly
   sourced or internally proved; or
2. add a stronger textbook/source note that states the theorem in ROOT's
   convention and gives the proof route.

Until then, ROOT should continue saying "source-backed theorem target" rather
than "publication-ready theorem."

## Boundary

No symbolic meaning is assigned to parity, solvability, or return. This packet
does not make biological, medical, fertility, pregnancy, embryology, or
developmental claims.
