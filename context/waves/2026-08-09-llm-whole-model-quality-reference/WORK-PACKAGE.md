# WP-SQ-058: whole-model quality reference

## Objective

Implement the smallest complete offline Rust vertical slice for the frozen
SmolLM2 whole-model quality control: exact artifact custody, one Candle owner
path, the specified 210 projection matrices, paired 2,048-token WikiText
blocks, capacity-matched quantized variants, exact serialized-bit accounting,
and fail-closed report acceptance.

## Delivered

- pinned artifact manifests with exact byte-length and SHA-256 verification for
  model, tokenizer, supporting tokenizer files, and WikiText-2 test Parquet;
- offline Parquet row joining, tokenizer enforcement, nonoverlapping block
  manifests, and accepted-versus-diagnostic evaluation modes;
- projection-matrix manifests for all 210 tensors plus retained-BF16 accounting;
- uniform INT2, unrestricted four-level, optimal additive four-level at group
  sizes 32 and 64, plus the uniform INT4-g64 sanity control;
- one Candle Llama owner path with BF16-owner repeat checks, reconstruction-free
  adapter checks, streamed paired metrics, exact report rejection, and a CLI
  adapter in `src/bin/llm_whole_model_quality.rs`;
- focused unit and integration tests for manifests, corpus blocking, grouping,
  quantizers, metrics, accounting, acceptance, and malformed inputs.
- an accepted 148-block, 302,956-position frozen-corpus result showing the
  additive variants remain nondominated at both group sizes.

## Held

- any activation-aware, kernel, runtime, device, safety, or novelty claim past
  the frozen quality-and-storage question.

## Closed scaling blocker

The frozen projection set contains 106,168,320 quantized weights:

| Group size | Groups | Weak partitions per group | Partition evaluations |
|---:|---:|---:|---:|
| 32 | 3,317,760 | 6,545 | 21,714,739,200 |
| 64 | 1,658,880 | 47,905 | 79,468,646,400 |

Direct reuse of the exact K4 fitter therefore requires 101,183,385,600 weak
partition evaluations before inference. A corrected release-profile one-block
diagnostic remained unfinished after more than ten minutes and was stopped.
Diagnostic reports are explicitly non-admissible by specification.

WP-SQ-060 supplies the reviewed mathematically equivalent scalable exact
fitter. It passes 6,144/6,144 frozen oracle comparisons, the 20x speedup gate,
and the 30-minute projected fitting gate without changing this evaluator's
report schema. The accepted full-corpus K5 run then completed and retained the
numerical result in `docs/LLM-WHOLE-MODEL-QUALITY-RESULT.md`.

## Exit gate

- the additive-fit scaling blocker is closed by WP-SQ-060;
- an accepted full-corpus run completes and its result document is added;
- no unresolved critical or major role finding remains;
- all repository validation gates pass.

All exit gates are closed. WP-SQ-058 is admitted.
