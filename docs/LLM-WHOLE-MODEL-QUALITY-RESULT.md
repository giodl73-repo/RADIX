# SmolLM2 Whole-Model Low-Bit Quality Result

Evidence state: **accepted frozen-corpus evaluation**

## Result

The optimal additive four-level format remains Pareto-nondominated against the
capacity-matched uniform INT2 and unrestricted four-level controls at both
group sizes. Under the frozen WP-SQ-057 decision rule, it is therefore
**eligible for a separately specified K7 kernel bakeoff**.

This eligibility is a quality-and-storage tradeoff result, not evidence that
two-bit quantization preserves the BF16 model's absolute quality. Every tested
two-bit variant degraded WikiText-2 perplexity severely.

| Variant | Mean NLL | Perplexity | Mean JS divergence | Top-token agreement | Total bits | Bits/source weight |
|---|---:|---:|---:|---:|---:|---:|
| BF16 owner | 8.9112 | 7,414.7 | 0 | 100.00% | 2,152,240,128 | 16.000 |
| Uniform INT2 g32 | 12.9782 | 432,882.6 | 0.5875 | 1.03% | 878,220,288 | 6.529 |
| Uniform INT2 g64 | 15.6922 | 6,532,155.1 | 0.6559 | 0.15% | 772,051,968 | 5.740 |
| Unrestricted four-level g32 | 11.0373 | 62,148.2 | 0.4855 | 11.03% | 1,090,556,928 | 8.107 |
| Unrestricted four-level g64 | 11.5913 | 108,147.8 | 0.5694 | 1.31% | 878,220,288 | 6.529 |
| Optimal additive g32 | 11.2918 | 80,163.6 | 0.5194 | 4.95% | 984,388,608 | 7.318 |
| Optimal additive g64 | 11.6499 | 114,676.7 | 0.5533 | 3.27% | 825,136,128 | 6.134 |
| Uniform INT4 g64 sanity control | 8.8681 | 7,101.5 | 0.1980 | 43.39% | 984,388,608 | 7.318 |

The owner and all candidates scored exactly 302,956 target positions across
148 complete 2,048-token blocks. The accepted report verified all pinned
artifact lengths and SHA-256 digests before parsing.

## Why additive is nondominated

At group size 32, unrestricted four-level has better NLL, divergence, and
top-token agreement, but additive saves 106,168,320 total bits by storing three
`f32` metadata values per group instead of four. Uniform INT2 is smaller but
substantially worse on every quality metric.

At group size 64, additive is smaller than unrestricted and has lower mean JS
divergence and higher top-token agreement, while unrestricted has lower mean
NLL. Uniform INT2 is again smaller but substantially worse on quality. No
capacity-matched format is no-worse on all four frozen dimensions, so the
dominance ledgers are empty at both group sizes.

The additive payload is 2.186x smaller than the BF16 owner at g32 and 2.608x
smaller at g64 after charging indices, all additive metadata, and retained BF16
tensors.

## Interpretation

The scalar additive format survives the predeclared K5 falsification rule:
its metadata reduction creates a real storage-quality tradeoff that ordinary
unrestricted four-level quantization does not dominate.

The result also shows that weight-only two-bit quantization of all 210 frozen
projection matrices is not a quality-preserving deployment recipe for this
model. Additive perplexity increases by 981% at g32 and 1,447% at g64,
reaching 10.81x and 15.47x the owner perplexity respectively. K7 may measure
whether additive decoding has an executable kernel advantage, but it must not
describe these checkpoints as acceptable model quality. Activation-aware
fitting remains a separate K6 experiment with independent calibration custody.

Uniform INT4 g64 nearly reproduces owner perplexity and serves only as the
specified higher-bit sanity control; it is excluded from the capacity-matched
two-bit dominance set.

## Reproduction

The ignored accepted report is:

```text
target/research/llm-whole-model-quality/accepted-report.txt
SHA-256 cc9122ab4b41207b7a67ba34ec803364b334254aa72e2b4b9af540d990e7fe4b
```

Reproduce it offline after placing the pinned artifacts from
`docs/LLM-QUALITY-SOURCE.md` under `target/research/`:

```powershell
cargo run --release --bin llm_whole_model_quality -- `
  target\research\llm-whole-model-quality\accepted-report.txt
```
