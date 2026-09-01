# ROOT-27 Findings

F-01. The Gaussian integer norm is:

```text
N(a + bi) = a^2 + b^2
```

F-02. The norm is multiplicative:

```text
N(zw) = N(z)N(w)
```

This is the algebraic bridge from rectangle diagonals to factorization.

F-03. A prime-root rectangle representation:

```text
p = a^2 + b^2
```

is equivalent to finding a Gaussian integer `a + bi` with norm `p`.

F-04. ROOT-23 already proved the easy obstruction for odd primes
`p == 3 mod 4`. ROOT-27 identifies the machinery needed for the converse,
but does not complete it.

F-05. The hard direction needs source-controlled lemmas about `Z[i]`, such as
Euclidean division, unique factorization, and the modular step that primes
`p == 1 mod 4` admit a square root of `-1` modulo `p`.

## Boundaries

- B-01. Do not mark Fermat's two-square theorem as proved by ROOT-27.
- B-02. Do not treat the complex plane as symbolic psychology.
- B-03. Do not erase the distinction between visual example and proof.
- B-04. Do not introduce historical priority claims without sources.

## Conclusion

ROOT-27 gives the prime-root atlas its next serious depth move. The roots are
not just diagonal pictures; the same equation enters an algebraic world where
norms, factors, and congruences explain why the mod-4 split is real.
