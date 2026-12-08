# WP-SQ-010: Queue-slot lifecycle bakeoff

## Objective

Test whether guarded axis exchange improves a four-state single-slot queue
lifecycle relative to exact packed-word compare-and-exchange.

## State cycle

```text
EMPTY(00) -> WRITING(10) -> READY(11) -> READING(01) -> EMPTY(00)
```

## In scope

- identical queue-slot algorithm over guarded-axis and packed-CAS models;
- strict lifecycle transitions and payload publication;
- observations, attempts, failures, and successful no-op RMW counts;
- complete cycle, rejection, payload, and threaded handoff tests;
- explicit negative or mixed results.

## Out of scope

- bounded multi-slot queue, MPMC fairness, or reclamation;
- elapsed-time benchmark claims;
- native Squarebit hardware or physical cost;
- formal arbitrary-history linearizability proof.

## Preregistered discriminators

- guarded rejection SHOULD avoid CAS when the guard axis differs;
- guarded rejection MAY perform a successful no-op RMW when only the target
  axis differs;
- exact packed CAS SHOULD attempt and fail once for either mismatch class;
- both models MUST publish and consume identical payload sequences.

## Exit gate

- every lifecycle edge passes for both models;
- both mismatch classes reproduce the preregistered cost distinction;
- threaded producer/consumer handoff preserves a deterministic sequence;
- role review records the negative as well as favorable guarded result;
- strict Rust and repository validation pass.
