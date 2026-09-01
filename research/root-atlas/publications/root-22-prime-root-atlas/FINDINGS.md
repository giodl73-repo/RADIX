# ROOT-22 Findings

F-01. Prime square roots give ROOT a clean general theorem:

```text
if p is prime, sqrt(p) is irrational
```

F-02. The proof is stronger when phrased through divisibility: if `p` divides
`a^2`, then `p` divides `a`. That makes the contradiction work for every prime,
not only for `2`.

F-03. Constructibility and simple visual representation are different claims.
Every positive integer square root is constructible, but not every `sqrt(p)`
has the same kind of memorable first diagram.

F-04. Small prime roots split into useful visual classes:

| Prime | Root | First ROOT representation | Note |
|---:|---|---|---|
| 2 | `sqrt(2)` | unit square diagonal | first ratio rupture |
| 3 | `sqrt(3)` | unit cube diagonal | dimensional transition |
| 5 | `sqrt(5)` | phi generator / pentagon algebra | self-similar proportion |
| 7 | `sqrt(7)` | mean-proportional construction | no simple integer-leg plane diagonal |
| 11 | `sqrt(11)` | mean-proportional construction | atlas placeholder |
| 13 | `sqrt(13)` | `2` by `3` rectangle diagonal | `13 = 2^2 + 3^2` |
| 17 | `sqrt(17)` | `1` by `4` rectangle diagonal | `17 = 1^2 + 4^2` |
| 19 | `sqrt(19)` | mean-proportional construction | atlas placeholder |

F-05. The atlas creates a better question than "which primes are special?"
The better question is: which representation first makes the root visible?

## Boundaries

- B-01. Do not attach symbolic meaning to prime roots without a labeled
  interpretation section.
- B-02. Do not imply that primes without two-square representations are less
  real, less geometric, or less constructible.
- B-03. Do not introduce Fermat's two-square theorem as proved here.
- B-04. Do not collapse `sqrt(p)` irrationality into decimal approximation.

## Conclusion

ROOT-22 gives ROOT a prime-root spine. Individual roots can remain vivid, but
the atlas keeps the general theorem and the construction classes visible.
