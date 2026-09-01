# ROOT-30 Findings

F-01. Factorization existence follows by norm descent. If a nonzero nonunit
Gaussian integer is not irreducible, it factors into nonunits with smaller
positive norms.

F-02. Since Gaussian norms are positive integers on nonzero elements, repeated
proper factorization cannot continue forever.

F-03. Bezout from ROOT-29 gives Euclid's lemma. If irreducible `pi` divides
`ab` and does not divide `a`, then `gcd(pi, a)` is a unit. Bezout gives:

```text
x pi + y a = 1
```

Multiplying by `b` shows `pi` divides `b`.

F-04. Euclid's lemma gives uniqueness. In two irreducible factorizations of
the same Gaussian integer, one irreducible on the left divides a product on
the right, so it divides one right-side factor and is therefore associate to
it. Cancel associates and repeat.

F-05. Units in `Z[i]` are:

```text
1, -1, i, -i
```

so uniqueness must always be stated up to order and multiplication by units.

## Boundaries

- B-01. ROOT-30 proves unique factorization in `Z[i]` as a draft internal
  theorem, not Fermat's two-square theorem.
- B-02. ROOT-30 does not prove the modular `sqrt(-1) mod p` lemma.
- B-03. ROOT-30 does not claim publication readiness without external algebra
  citations or role approval.
- B-04. Factorization has no symbolic hierarchy in this packet.

## Conclusion

ROOT-30 closes the algebraic UFD debt opened by ROOT-27. The Gaussian integers
now have a draft internal proof path from Euclidean division to unique
factorization. The remaining two-square theorem debt is number-theoretic:
showing how primes `p == 1 mod 4` produce a square root of `-1` modulo `p`.
