# WP-SQ-021: GF(4) four-of-two erasure reference

## Objective

Implement the admitted fixed generator, encoding, deterministic recovery,
consistency validation, and exhaustive correctness suite in Rust.

## In scope

- fixed `4 x 2` generator and two-to-four encoding;
- recovery through typed, packed-LUT, and X/Y RREF;
- first-two-survivor selection and all-survivor validation;
- typed insufficient, inconsistent, rank, and backend failures;
- exhaustive messages, masks, row pairs, and complete-word single corruptions.

## Out of scope

- general code parameters or larger finite fields;
- unknown-error correction, authenticity, or probabilistic channels;
- encoding/checking lowering or end-to-end performance trace;
- circuit, device, reliability, defect-rate, or novelty claims.

## Exit gate

- all generator row pairs have rank two;
- every message recovers for every mask with at least two survivors and every
  backend;
- every zero/one-survivor mask fails exactly;
- every single substitution in a complete codeword is detected;
- strict Rust, repository, and role gates pass.
