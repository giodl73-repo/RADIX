# SmolLM2 Whole-Model Quality Source Record

The first whole-model quality control retains the SmolLM2-135M checkpoint used
by the earlier tensor experiments and adds immutable tokenizer, configuration,
and WikiText-2 test-corpus custody.

## Model repository

Repository: `HuggingFaceTB/SmolLM2-135M`  
Revision: `93efa2f097d58c2a74874c7e644dbc9b0cee75a2`  
License: Apache-2.0

| File | Bytes | SHA-256 |
|---|---:|---|
| `model.safetensors` | 269,060,552 | `80521b40281d6ce74e35c9282c22539e75aa0ac8578892b2a59955ef78d55da1` |
| `config.json` | 704 | `1d556eab73b69c7f11f64c557a2f9c6f440bd4c6b89bb2584a6b498c92603843` |
| `generation_config.json` | 111 | `2056c988e990b0d13670f63f2f3b87b3b6d07edaf7a3416998ba27dab2d8a059` |
| `tokenizer.json` | 2,104,556 | `9ca9acddb6525a194ec8ac7a87f24fbba7232a9a15ffa1af0c1224fcd888e47c` |
| `tokenizer_config.json` | 3,658 | `4bb9af56a342753d39374f4016a16574cab299fe088e896f425ce3c433f61424` |
| `special_tokens_map.json` | 831 | `e786b595b9a23148bf1630df78d9037a048ea671e48bfd3549a1e3c233742bb3` |
| `merges.txt` | 466,391 | `0b54e8aa4e53d5383e2e4bc635a56b43f9647f7b13832d5d9ecd8f82dac4f510` |
| `vocab.json` | 800,662 | `82b84012e3add4d01d12ba14442026e49b8cbbaead1f79ecf3d919784f82dc79` |

The model card identifies SmolLM2-135M as an English Llama-family base model
trained in BF16. The pinned configuration declares 134,515,008 parameters,
30 layers, hidden size 576, intermediate size 1,536, nine attention heads,
three key/value heads, vocabulary size 49,152, tied embeddings, and an
8,192-token context limit.

## Evaluation corpus

Repository: `Salesforce/wikitext`  
Revision: `b08601e04326c79dfdd32d625aee71d232d685c3`  
Configuration: `wikitext-2-raw-v1`  
Split: `test`  
Declared licenses: CC BY-SA 3.0 and GFDL

| File | Rows | Bytes | SHA-256 |
|---|---:|---:|---|
| `test-00000-of-00001.parquet` | 4,358 | 732,610 | `5f1bea067869d04849c0f975a2b29c4ff47d867f484f5010ea5e861eab246d91` |

The file is the LFS object recorded at the pinned dataset revision. The
experiment reads its `text` column in physical row order and joins rows with
exactly `"\n\n"`, matching the WikiText-2 preparation used by GPTQ while
removing unpinned dataset-loader behavior.

## Custody

Files belong under:

```text
target/research/smollm2-135m/
target/research/wikitext-2-raw-v1/
```

Both directories are ignored. The Rust evaluator must operate offline after
verifying exact byte counts and SHA-256 digests. No model, tokenizer, corpus,
reconstructed checkpoint, or raw logit payload is committed.

This record establishes source identity and licenses. It does not establish
WikiText-2 representativeness, model safety, deployment fitness, or
quantization quality.
