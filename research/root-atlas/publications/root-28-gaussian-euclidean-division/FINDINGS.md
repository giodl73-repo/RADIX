# ROOT-28 Findings

F-01. For nonzero `beta` in `Z[i]`, divide in `C`:

```text
z = alpha / beta
```

F-02. A nearest Gaussian integer `q = m + ni` can be chosen so that:

```text
|Re(z - q)| <= 1/2
|Im(z - q)| <= 1/2
```

F-03. Therefore:

```text
N(z - q) <= (1/2)^2 + (1/2)^2 = 1/2 < 1
```

F-04. With `r = alpha - q beta`:

```text
r = beta(z - q)
N(r) = N(beta)N(z - q) < N(beta)
```

F-05. This proves Euclidean division in `Z[i]` by the norm.

## Boundaries

- B-01. ROOT-28 proves Euclidean division, not unique factorization in full.
- B-02. ROOT-28 does not prove Fermat's two-square theorem.
- B-03. ROOT-28 does not prove the `sqrt(-1) mod p` lemma.
- B-04. The lattice diagram is proof support, not symbolic interpretation.

## Conclusion

ROOT-28 upgrades ROOT-27 from roadmap to proof work. The first Gaussian-integer
machine part is now internal: division works because every complex quotient is
within squared distance at most `1/2` of a Gaussian integer.
