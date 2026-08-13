# Compositional Language Encoding Bakeoff

Status: **specified** (`WP-SQ-073`)

## Purpose

Test whether an explicit Boolean product-state encoding helps preserve
compositional linguistic features and generalize to unseen combinations.

This is a symbolic semantic-encoding experiment. It is not an LLM,
tokenization, translation, generation, or natural-language-understanding
benchmark.

## Falsifiable thesis

Conventional whole-symbol IDs and whole-example embeddings can memorize seen
utterances but do not expose how familiar semantic atoms recombine. A named
`B^n` product state may support exact reconstruction, local semantic edits,
and systematic holdout decoding with fewer stored coordinates.

The Squarebit-specific thesis fails unless the product-state encoding separates
from an ordinary packed binary feature vector with the same bits and schema.
Factored one-hot and learned factored embeddings remain additional strong
owners.

## Frozen corpora

V1 generates two complete deterministic synthetic corpora.

### Navigation commands

Semantic factors:

- primitive: `walk`, `jump`, `push`, `pull` (two bits);
- direction: `left`, `right`;
- manner: `slowly`, `quickly`;
- count: `once`, `twice`;
- polarity: affirmative, negated.

Canonical surface form:

```text
[do not] PRIMITIVE DIRECTION MANNER COUNT
```

All `64` semantic combinations exist exactly once.

### Event descriptions

Semantic factors:

- agent: `robot`, `child`, `artist`, `scientist` (two bits);
- predicate: `sees`, `helps`, `follows`, `avoids` (two bits);
- patient class: animate, inanimate;
- tense: present, past;
- polarity: affirmative, negated.

Canonical surface forms use two templates, one active and one declared
role-marked paraphrase. The semantic target is agent/predicate/patient-class/
tense/polarity, not the template identity.

All `128` semantic combinations appear under both templates.

## Splits

Each corpus retains:

1. **IID:** deterministic stratified 75/25 split.
2. **Lexical recombination:** one primitive or predicate is seen with every
   atomic factor value but held out from selected multi-factor combinations.
3. **Cross-feature:** selected polarity × tense/count × argument combinations
   are absent from training while every atom and every pairwise value appears
   elsewhere.
4. **Template transfer:** event meanings train under one template and test
   under the paraphrase.

Split membership is computed from semantic ordinals before surface rendering.
No result-dependent exclusions or resampling are allowed.

## Encodings

| ID | Representation |
|---|---|
| `PRODUCT-STATE` | Typed named `DimBit<N>` axes, packed to the minimum whole bytes. |
| `PACKED-FEATURES` | Ordinary integer bitfield with identical bit order and payload. Mandatory semantic alias. |
| `FACTORED-ONE-HOT` | Concatenated one-hot vector per categorical factor. |
| `WHOLE-ONE-HOT` | One coordinate per complete semantic combination. |
| `FACTORED-DENSE` | Deterministically trained embeddings per factor, summed before decoding. |
| `WHOLE-DENSE` | Deterministically trained embedding per complete training combination; unseen combinations use the frozen unknown vector. |

All learned representations use the same deterministic optimizer, seed,
decoder loss, epoch budget, and dimension sweep. Hyperparameters are fixed
before holdout scoring.

## Tasks and metrics

For every corpus, split, encoding, and learned dimension:

- exact full-vector semantic reconstruction accuracy;
- per-factor accuracy;
- train versus holdout accuracy;
- encoded payload bits per example;
- learned parameter bits;
- peak temporary bytes;
- encoding and decoding latency;
- edit locality for polarity, tense/count, and one lexical-factor change;
- coordinate-to-factor alignment score;
- deterministic output digest.

The semantic decoder is trained only on the split's training partition.
Exact-match requires every target factor to match.

Latency is descriptive in V1. It is not part of the semantic classification,
so arbitrary pairwise timing directions do not gate second-process admission.
The product/packed alias reuses one retained measurement, preventing naming
from creating a timing distinction.

## Strong controls and alias gate

`PRODUCT-STATE` and `PACKED-FEATURES` contain the same bits, use the same
decoder features, and must have identical digests, storage, accuracy, edit
locality, and timing within the declared noise guard. Any difference is a
benchmark defect, never Squarebit evidence.

`FACTORED-ONE-HOT` is the strongest explicit conventional semantic-feature
control. `FACTORED-DENSE` is the strongest learned compositional control.
Whole-symbol controls test the deletion target, not the state of the art.

## Decision rule

Classify separately:

- **factorization useful:** product/packed factor encodings strictly improve
  systematic exact-match or edit locality over both whole-symbol controls
  without losing exact reconstruction;
- **Squarebit-specific:** `PRODUCT-STATE` strictly improves a declared metric
  over `PACKED-FEATURES` without greater storage or model parameters;
- **semantic only:** product/packed tie strong factored controls while beating
  at least one whole-symbol control;
- **null:** factor-preserving encodings provide no systematic or locality
  benefit;
- **held:** aliases diverge, learned results are unstable, or either corpus
  fails exact target custody.

Measured promotion requires both corpora and a second independent process.

## External comparators

- Lake and Baroni, *Generalization without Systematicity* (SCAN), ICML 2018:
  https://arxiv.org/abs/1711.00350
- Kim and Linzen, *COGS*, EMNLP 2020:
  https://aclanthology.org/2020.emnlp-main.731/
- Kleyko et al., *Vector Symbolic Architectures as a Computing Framework for
  Emerging Hardware*, Proceedings of the IEEE 2022:
  https://arxiv.org/abs/2106.05268

These establish systematic splits, semantic parsing, role/filler binding, and
strong distributed controls. They do not establish a Squarebit mechanism.

## Boundaries

Unsupported in V1:

- claims about ambiguity, synonymy, pragmatics, discourse, or open vocabulary;
- claims about tokenizer efficiency or LLM perplexity;
- claims that synthetic semantic decoding predicts real NLP quality;
- hardware, energy, density, or novelty claims;
- replacing embeddings or feature structures in production systems.

## Exit gate for WP-SQ-074

- corpus and split digests are deterministic;
- all atoms occur in training and every holdout is genuinely combinatorial;
- product/packed alias identity passes;
- both strong factored controls are retained;
- accepted and structured-failure fixtures are present;
- two-process classification agrees;
- no unresolved critical or major role finding.
