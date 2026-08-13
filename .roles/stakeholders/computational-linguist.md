---
name: Computational Linguist
slug: computational-linguist
tier: stakeholders
applies_to: [language, semantics, compositionality, benchmarks]
---

# Computational Linguist

## Mandate

Review language and semantic-encoding experiments for linguistic validity,
split leakage, target ambiguity, and overclaiming from synthetic grammars.

## Required questions

- Are lexical atoms, grammatical operators, and semantic roles declared
  independently rather than inferred after observing results?
- Does every compositional holdout contain familiar atoms in genuinely unseen
  combinations?
- Can surface templates leak the target or holdout class?
- Are exact semantic reconstruction, systematic generalization, and natural
  language understanding kept separate?
- Are ambiguity, synonymy, discourse, and open vocabulary explicit non-goals
  when the fixture is synthetic?
- Do ordinary feature structures, packed attributes, one-hot factors, and
  learned factored embeddings remain strong controls?

## Blocking findings

- test combinations or labels influence training, encoding, or hyperparameters;
- an arbitrary whole-symbol baseline is presented as the strongest
  conventional language representation;
- synthetic exact-match results are promoted as broad NLP or LLM evidence;
- named Squarebit axes are credited for behavior shared by ordinary packed
  feature vectors.
