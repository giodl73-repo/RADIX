# ROOT-52: Period Endpoint Sign

Status: draft-started
Claim stage: proof-appendix scaffold, not publication-ready

## 1. Why This Comes Next

ROOT-51 built the bridge:

```text
convergent pair -> p_n^2 - D q_n^2
```

ROOT-52 adds the next local fact needed by ROOT-48: the sign at the end of one
continued-fraction period.

This still does not finish the full negative Pell theorem. It explains the
seed-producing direction.

## 2. Endpoint Setup

Let `D` be a nonsquare positive integer and write:

```text
sqrt(D) = [a0; overline(a1, ..., aL)]
```

where the repeating block has length `L`.

Let:

```text
p_{L-1} / q_{L-1}
```

be the convergent that uses partial quotients through `a_{L-1}`:

```text
[a0; a1, ..., a_{L-1}]
```

In the standard square-root expansion, the period block closes with
`aL = 2a0`. This indexing convention matters because including `aL` moves one
convergent past the endpoint used in the sign formula.

## 3. Endpoint-Sign Formula

The formula ROOT needs is:

```text
p_{L-1}^2 - D q_{L-1}^2 = (-1)^L
```

So:

```text
L odd  -> p_{L-1}^2 - D q_{L-1}^2 = -1
L even -> p_{L-1}^2 - D q_{L-1}^2 = 1
```

This gives a clean seed-producing rule:

```text
odd period -> negative Pell seed
```

## 4. Status Map

![Period endpoint sign](figures/period-endpoint-sign.svg)

The route is:

```text
period length L -> endpoint convergent -> norm sign (-1)^L
```

## 5. Sample Verification

ROOT-49's odd-period rows verify the seed direction:

| D | L | Endpoint convergent | Norm |
|---:|---:|---|---:|
| `2` | `1` | `1/1` | `-1` |
| `5` | `1` | `2/1` | `-1` |
| `10` | `1` | `3/1` | `-1` |
| `13` | `5` | `18/5` | `-1` |
| `17` | `1` | `4/1` | `-1` |
| `26` | `1` | `5/1` | `-1` |
| `29` | `5` | `70/13` | `-1` |

Even-period sample rows give norm `1` at the first-period endpoint:

| D | L | Endpoint convergent | Norm |
|---:|---:|---|---:|
| `3` | `2` | `2/1` | `1` |
| `7` | `4` | `8/3` | `1` |
| `19` | `6` | `170/39` | `1` |

These examples test the formula. They do not prove the full classification by
themselves.

## 6. What Remains Outside This Slice

ROOT-52 does not prove the full negative Pell iff theorem.

It does not yet prove:

- the period-endpoint sign formula from complete quotients;
- why an even period blocks every possible negative Pell solution;
- all indexing conventions across alternate continued-fraction texts.

Those tasks remain publication-gated.

## 7. What This Adds to ROOT

ROOT now has a clearer ladder:

1. convergents produce integer pairs;
2. integer pairs produce Pell norm candidates;
3. period endpoints produce sign `(-1)^L`;
4. odd period supplies the negative Pell seed;
5. norm-`1` units then generate the ladder from that seed.

That is a real mechanism, not pattern matching.

## 8. Boundary

ROOT-52 does not say:

- the full parity theorem is proved;
- every convergent has norm `1` or `-1`;
- period parity is numerological evidence;
- signs, parity, or seed size encode biological or developmental claims.

No biological, medical, fertility, pregnancy, embryology, or developmental
claim is made.

## 9. Publication Gate

Before publication, ROOT-52 needs:

- a standard continued-fraction source;
- a proof from complete quotient identities;
- a notation cross-check with ROOT-43 and ROOT-51, especially the `L-1`
  endpoint convention;
- integration into a full proof of ROOT-48.

## 10. Next Move

ROOT can now continue by:

1. proving the endpoint-sign formula from complete quotient identities;
2. proving the even-period nonexistence direction;
3. expanding the generated table range; or
4. building a real-quadratic unit table.
