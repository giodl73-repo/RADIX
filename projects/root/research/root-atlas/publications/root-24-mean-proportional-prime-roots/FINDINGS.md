# ROOT-24 Findings

F-01. Non-rectangle prime roots are still exactly geometric. They need the
mean-proportional construction rather than an integer-sided rectangle.

F-02. If a segment is split into lengths `1` and `p`, and a semicircle is drawn
on the whole segment, the perpendicular height at the split has length
`sqrt(p)`.

F-03. The proof uses the right-triangle altitude theorem:

```text
h^2 = 1 * p
h = sqrt(p)
```

F-04. `sqrt(7)` is the best first example because ROOT-23 already showed that
`7 == 3 mod 4`, so `sqrt(7)` is not an integer-rectangle diagonal.

F-05. This construction repairs a subtle bias in the atlas: rectangle-visible
does not mean more geometric. It only means one representation class is
available.

## Boundaries

- B-01. Do not claim the construction is historically described in this exact
  modern notation.
- B-02. Do not imply non-rectangle prime roots are less real or less exact.
- B-03. Do not attach symbolic meaning to the vertical height.
- B-04. Do not replace exact construction with decimal approximation.

## Conclusion

ROOT-24 gives non-rectangle prime roots their own visual dignity. `sqrt(7)` is
not a failed rectangle. It is a mean proportional between `1` and `7`.
