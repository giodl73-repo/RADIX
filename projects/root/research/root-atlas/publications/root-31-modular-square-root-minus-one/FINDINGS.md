# ROOT-31 Findings

F-01. Wilson's theorem says that for prime `p`:

```text
(p - 1)! == -1 mod p
```

F-02. Let:

```text
x = ((p - 1) / 2)!
```

F-03. The upper half of `(p - 1)!` can be rewritten modulo `p` as negatives of
the lower half:

```text
(p - 1)(p - 2)...((p + 1) / 2) == (-1)(-2)...(-((p - 1) / 2)) mod p
```

F-04. If `p == 1 mod 4`, then `(p - 1) / 2` is even, so the negative signs
multiply to `+1`.

F-05. Therefore:

```text
(p - 1)! == x^2 mod p
```

and Wilson gives:

```text
x^2 == -1 mod p
```

## Boundaries

- B-01. ROOT-31 proves the Wilson-to-square-root step, not Wilson's theorem
  itself.
- B-02. ROOT-31 does not yet assemble Fermat's two-square theorem.
- B-03. `p == 1 mod 4` is a congruence condition, not symbolic rank.
- B-04. The lemma is number theory, not biological analogy.

## Conclusion

ROOT-31 supplies the modular bridge left open by ROOT-30. Once Wilson's theorem
is either cited or proved internally, primes `p == 1 mod 4` have a square root
of `-1` modulo `p`, which is the missing input for the Gaussian-integer proof
route.
