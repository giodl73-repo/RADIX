# ROOT-23 Findings

F-01. A prime root has an integer-rectangle diagonal representation exactly
when the prime is a sum of two squares.

F-02. The easy obstruction is enough to explain half the atlas:

```text
odd prime p == 3 mod 4 -> p is not a sum of two squares
```

F-03. Fermat's two-square theorem supplies the full classification:

```text
prime p = a^2 + b^2 iff p = 2 or p == 1 mod 4
```

ROOT-23 states this theorem but does not prove the hard converse.

F-04. Small prime roots through `47` split cleanly:

| Prime | Mod 4 | Integer rectangle? | Representation |
|---:|---:|---|---|
| 2 | 2 | yes | `1^2 + 1^2` |
| 3 | 3 | no | mean-proportional route |
| 5 | 1 | yes | `1^2 + 2^2` |
| 7 | 3 | no | mean-proportional route |
| 11 | 3 | no | mean-proportional route |
| 13 | 1 | yes | `2^2 + 3^2` |
| 17 | 1 | yes | `1^2 + 4^2` |
| 19 | 3 | no | mean-proportional route |
| 23 | 3 | no | mean-proportional route |
| 29 | 1 | yes | `2^2 + 5^2` |
| 31 | 3 | no | mean-proportional route |
| 37 | 1 | yes | `1^2 + 6^2` |
| 41 | 1 | yes | `4^2 + 5^2` |
| 43 | 3 | no | mean-proportional route |
| 47 | 3 | no | mean-proportional route |

F-05. The classification sharpens ROOT's language: "not a rectangle diagonal"
does not mean "not geometric." It only means the first clean integer-rectangle
picture is unavailable.

## Boundaries

- B-01. Do not present Fermat's two-square theorem as proved in this paper.
- B-02. Do not imply primes with `p == 3 mod 4` are less geometric or less
  important.
- B-03. Do not attach mystical meaning to the mod-4 split.
- B-04. Do not confuse approximate decimal drawing with exact representation.

## Conclusion

ROOT-23 gives the prime-root atlas a real classification axis. Prime roots can
be irrational, constructible, and still differ sharply in whether an
integer-sided rectangle makes them visible.
