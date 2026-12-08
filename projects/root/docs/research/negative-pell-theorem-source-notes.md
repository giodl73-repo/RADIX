# Negative Pell Theorem Source Notes

Status: active source notes
Owner packet: ROOT-55

## Scope

These notes gather external source custody for the negative Pell period-parity
thread:

```text
x^2 - D y^2 = -1
```

ROOT's current internal packets already scaffold the computation, convergent
recurrences, endpoint sign, nonexistence direction, and complete-quotient proof
route. This note does not finish that proof. It records which external sources
can support which parts of the next proof pass.

## Source Custody Table

| Source | Source class | Supports | Use boundary |
|---|---|---|---|
| MathWorld, "Pell Equation" | Online mathematical reference | Convergent recurrence, determinant identity, norm identity, and a negative-Pell period criterion. | Useful for orientation and formula cross-checking. Its period indexing differs from ROOT's convention, so direct quotation of the parity criterion must be translated before use. |
| Bruce Ikenaga, "The Fermat-Pell Equation" | University lecture notes | Direct statement that even continued-fraction period gives no negative Pell solution and odd period gives negative Pell solutions at specified convergents. | Good theorem orientation and examples; still not the final publication-grade proof source by itself. |
| Chiang, Kong, Ma, and Wang, "The solvability of the negative Pell equation" | Peer-reviewed article, Notes on Number Theory and Discrete Mathematics 24(3), 2018 | Modern context that negative-Pell solvability has established criteria involving simple continued-fraction period length, plus an independent infinite-descent construction. | Use for contemporary context and reference trail; ROOT should not replace the period-parity proof with this article's separate construction without a dedicated reading pass. |
| H. W. Lenstra Jr., "Solving the Pell Equation" | AMS Notices article, 2002 | General Pell background, historical framing, and computational context. | Use as high-authority general context; do not cite it as the precise negative-period theorem source unless the exact passage is checked. |

## Indexing Gate

ROOT counts the period length `L` of `sqrt(D)` as the repeated block including
the closing `2a0` term:

```text
sqrt(D) = [a0; overline(a1, ..., a_(L-1), 2a0)]
```

With this convention:

```text
L odd <=> x^2 - D y^2 = -1 has integer solutions
L even <=> x^2 - D y^2 = -1 has no integer solutions
```

MathWorld uses an indexing convention where the displayed pre-closing sequence
has length `r` and the closing `2a0` sits after that sequence. Under that
convention, its `r even` criterion translates to ROOT's `L = r + 1` odd
criterion. ROOT must carry this translation in any future citation or figure.

## Checked Examples

Ikenaga's examples align with ROOT's table:

```text
D = 14 has even period and no negative Pell solution.
D = 41 has odd period and seed solution 32^2 - 41 * 5^2 = -1.
```

ROOT-50's script remains the local reproducibility check for the `D = 2..30`
sample table.

## Publication Gates

Before ROOT promotes the negative Pell parity theorem to publication-ready
status, it still needs:

1. A textbook or peer-reviewed source for the exact period-parity theorem in
   ROOT's indexing convention, or a fully written internal proof with cited
   complete-quotient lemmas.
2. A source-backed proof of the reverse direction:
   negative Pell solution implies odd period.
3. A citation note explaining any period-index translation.
4. A statement separating theorem status from examples, tables, and visual
   explanation.

## Boundary Notes

- These notes do not make biological, medical, fertility, pregnancy,
  embryology, or developmental claims.
- No symbolic or mystical meaning is assigned to parity, solvability, or
  period return.
- Online references can guide the proof route but do not remove ROOT's proof
  obligations.
