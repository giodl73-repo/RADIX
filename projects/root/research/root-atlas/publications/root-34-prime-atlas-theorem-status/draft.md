# ROOT-34: Prime Atlas Theorem Status

Status: draft-started
Claim stage: theorem-status audit, not publication release

## 1. Why This Packet Exists

ROOT-23 classified prime roots by whether they can appear as diagonals of
integer-sided rectangles. At first, the hard direction of the two-square
theorem was treated as source debt.

ROOT-27 through ROOT-33 changed the internal status. ROOT now has a draft proof
route through Gaussian integers, modular arithmetic, and Wilson's theorem.

ROOT-34 records what this means and what it does not mean.

## 2. Current Theorem Chain

The classification used by ROOT-23 is:

```text
prime p = a^2 + b^2 iff p = 2 or p == 1 mod 4
```

The internal chain is now:

```text
ROOT-27  Gaussian norm route
ROOT-28  Euclidean division in Z[i]
ROOT-29  Gaussian gcd and Bezout
ROOT-30  Gaussian unique factorization
ROOT-31  x^2 == -1 mod p for p == 1 mod 4
ROOT-33  Wilson theorem proof
ROOT-32  hard direction assembly
ROOT-23  rectangle-diagonal classification
```

The order above is logical rather than chronological, because ROOT-33 supplies
the Wilson proof used by ROOT-31.

## 3. Status Map

![Prime atlas theorem status](figures/prime-atlas-theorem-status.svg)

| Layer | ROOT packets | Status | What the label permits |
|---|---|---|---|
| Sample rows | ROOT-25, ROOT-26 | buyer sample candidate | Use as examples if theorem/construction labels are visible. |
| Construction route | ROOT-24, ROOT-26 | internal construction proof | Show non-rectangle roots by mean proportional. |
| Obstruction route | ROOT-23 | internal draft proof | Explain why `3 mod 4` primes are not integer-rectangle diagonals. |
| Theorem route | ROOT-27 through ROOT-33 | internal draft proof | Support the full classification inside the repo. |
| Publication gate | ROOT-34 | source-gated | Require citations and proof polish before final publication. |

## 4. What ROOT Has Learned

ROOT has learned that the prime-root split is not merely a table pattern. The
visible rectangle rows sit on a theorem chain:

- integer rectangle diagonals are sums of two squares;
- odd prime sums of two squares cannot be `3 mod 4`;
- primes `1 mod 4` require the Gaussian integer route for the converse;
- Wilson's theorem supplies the modular square root of `-1`;
- Gaussian unique factorization turns that modular input into a norm
  representation.

This is deeper than listing `sqrt(13)` and `sqrt(17)`. Those examples are now
front doors into a proof structure.

## 5. Buyer Sample Decision

ROOT-22 through ROOT-34 can become a private buyer-facing sample packet if the
packet is labeled carefully:

```text
Examples: sample-ready
Theorem chain: internal draft proof
Publication status: citation pending
```

The sample should not imply that every proof is final. It can show the research
method: begin with visual roots, find a classification, discover proof debt,
build the theorem chain, and then audit readiness.

## 6. Publication Gate

Before publication, ROOT needs:

- standard citations for Fermat's two-square theorem and Wilson's theorem;
- external references for Gaussian integers as a Euclidean domain and UFD;
- proof-expansion passes on ROOT-28 through ROOT-33;
- a decision about whether ROOT-23 imports the proof summary or links to a
  separate theorem appendix;
- final role review after citations are attached.

## 7. Boundary

ROOT-34 does not add symbolic meaning to prime classes. It does not claim that
one prime class is better, more natural, or more important than another.

ROOT-34 also does not make biological, medical, fertility, pregnancy,
embryology, or developmental claims. Any later Fibonacci or natural-form work
must pass its own source and role gates.

## 8. Next Move

The next ROOT decision is editorial:

1. make ROOT-22 through ROOT-34 a labeled sample packet; or
2. harden ROOT-28 through ROOT-33 into a publication-grade theorem appendix; or
3. move into constructible numbers and keep the proof chain as internal
   scaffolding for now.
