# ROOT-85: Three Square Roots, Three Exact Cycles

Status: private rendered teaching sample

| Root | Continued fraction | Full block length | First four convergents | Norms `p^2-Dq^2` |
|---|---|---:|---|---|
| `sqrt(2)` | `[1; overline(2)]` | 1 | `1/1, 3/2, 7/5, 17/12` | `-1, +1, -1, +1` |
| `sqrt(3)` | `[1; overline(1, 2)]` | 2 | `1/1, 2/1, 5/3, 7/4` | `-2, +1, -2, +1` |
| `sqrt(5)` | `[2; overline(4)]` | 1 | `2/1, 9/4, 38/17, 161/72` | `-1, +1, -1, +1` |

The rows are derived by `p_n=a_n p_(n-1)+p_(n-2)` and
`q_n=a_n q_(n-1)+q_(n-2)`, from `p_(-2)=0`, `p_(-1)=1`, `q_(-2)=1`, and
`q_(-1)=0`. The build script recomputes and asserts every displayed row.

These are exact examples. ROOT-83/84 support the forward theorem that a
positive nonsquare integer square root has an eventually periodic continued
fraction. This sheet does not prove the full Lagrange equivalence, a general
best-approximation result, or that all convergents have norm `+/-1`.

Rendered artifact: `output/pdf/root-continued-fractions-comparison.pdf`.
