# Negative Pell Period Parity

Status: Markdown publication package ready; rendered artifact pending
Owner: ROOT-71

## Theorem

Let `D` be a positive nonsquare integer. Let:

```text
sqrt(D) = [a0; overline(a1, ..., a_(L-1), 2a0)]
```

where `L` is the full repeated-block period, including the closing `2a0`.
Then:

```text
x^2 - D y^2 = -1 has integer solutions
iff
L is odd.
```

## Meaning

The negative Pell branch is not always present. Its existence is decided by
the parity of the continued-fraction period of `sqrt(D)`.

For example:

```text
sqrt(2) = [1; overline(2)]
L = 1
1^2 - 2*1^2 = -1
```

The odd period produces a seed solution.

By contrast, `sqrt(14)` has even period, so the equation:

```text
x^2 - 14y^2 = -1
```

has no integer solution.

## Proof Sketch

ROOT uses convergents:

```text
A_n / B_n
```

and complete quotients:

```text
alpha_k = (sqrt(D) + P_k) / Q_k.
```

The central identity is:

```text
A_n^2 - D B_n^2 = (-1)^(n+1) Q_(n+1).
```

At the period endpoint:

```text
Q_L = 1.
```

So:

```text
A_(L-1)^2 - D B_(L-1)^2 = (-1)^L.
```

If `L` is odd, the endpoint convergent solves negative Pell.

Conversely, suppose:

```text
x^2 - D y^2 = -1.
```

The approximation is strong enough to force `x/y` to be a continued-fraction
convergent:

```text
x/y = A_n/B_n.
```

The norm identity then gives:

```text
Q_(n+1) = 1
n + 1 is odd.
```

ROOT-70 proves that `Q_k = 1` forces `k` to be a period-return index. Thus:

```text
L divides n + 1.
```

Since `n + 1` is odd, `L` is odd.

## Proof Appendix Map

| Step | ROOT packet | Role |
|---|---|---|
| Solution implies convergent | ROOT-59 | Pulls negative Pell solutions into continued fractions. |
| Negative-norm convergent forces `Q_(n+1)=1` | ROOT-60 | Reduces endpoint placement to Q-return. |
| Conditional Q-return divisibility | ROOT-61 | First reduced-state proof route. |
| Complete-quotient norm identity | ROOT-64 and ROOT-69 | Supplies the norm bridge. |
| Release-gate correction | ROOT-68 | Keeps source and proof standards conservative. |
| Proof completion | ROOT-69 | Assembles recurrence, determinant, norm, and reverse reduction. |
| Reduced-state return proof | ROOT-70 | Removes the final internal proof gate. |

## Citation And Attribution

Primary external check:

```text
R. A. Mollin and A. Srinivasan,
"Pell Equations: Non-Principal Lagrange Criteria and Central Norms,"
Canadian Mathematical Bulletin 55(4), 2012, 774-782.
DOI: 10.4153/CMB-2011-118-9.
```

Supporting checks:

```text
Wieb Bosma and Cor Kraaikamp, "Continued Fractions,"
Nijmegen course notes, 2012-2013.

Eric W. Weisstein, "Pell Equation," MathWorld.

Bruce Ikenaga, "The Fermat-Pell Equation," Millersville University.
```

Unchecked cross-check targets:

```text
R. A. Mollin, "Fundamental Number Theory with Applications,"
second edition, Corollary 5.7, page 236.

C. D. Olds, "Continued Fractions,"
Anneli Lax New Mathematical Library 9.
```

These book targets are not represented as checked theorem text.

## Publication State

This Markdown packet is ready as a private publication source document.

It is not yet a rendered public artifact. Before PDF, site, or formal public
release, ROOT should:

1. choose final citation style;
2. decide whether PROOF validation applies to the rendered artifact;
3. add a diagram only if the final format benefits from one;
4. run the final role review on the rendered output.

## Boundary

This packet is only about a mathematical theorem. It adds no symbolic,
mystical, biological, medical, fertility, pregnancy, embryology, or
developmental claim.
